use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tauri::{AppHandle, Emitter};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

use super::permissions::{strip_scope, to_host_path};
use super::protocol::{Request, Response};
use super::session::{GuestInfo, NetState};
use super::transport::{accept_handshake, SecureChannel};
use crate::commands::properties_cmds;
use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::fs::transfer::{self, MAX_CHUNK};
use crate::locking::LockManager;

pub struct HostCtx {
    pub root: PathBuf,
    pub locks: Arc<LockManager>,
    pub net: Arc<NetState>,
    pub app: AppHandle,
}

pub async fn run(ctx: Arc<HostCtx>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let ctx = ctx.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = handle(stream, addr, ctx).await {
                        eprintln!("[réseau] {addr} : {e}");
                    }
                });
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
}

async fn authenticate(stream: TcpStream, pin: &str) -> AppResult<(SecureChannel, String)> {
    let mut chan = accept_handshake(stream, pin).await?;
    match chan.recv::<Request>().await? {
        Request::Hello { name } => Ok((chan, name)),
        _ => Err(AppError::Net("première requête inattendue".into())),
    }
}

fn clean_name(name: String) -> String {
    let trimmed: String = name.trim().chars().take(40).collect();
    if trimmed.is_empty() {
        "Invité".to_string()
    } else {
        trimmed
    }
}

async fn handle(stream: TcpStream, addr: SocketAddr, ctx: Arc<HostCtx>) -> AppResult<()> {
    // Sans invitation active, on ferme sans rien répondre.
    let Some(invitation) = ctx.net.begin_attempt() else {
        return Ok(());
    };

    let (mut chan, name) = match tokio::time::timeout(
        Duration::from_secs(15),
        authenticate(stream, &invitation.pin),
    )
    .await
    {
        Ok(result) => result?,
        Err(_) => return Err(AppError::Net("authentification trop longue".into())),
    };

    // PIN correct : l'invitation est consommée.
    ctx.net.clear_invitation();

    let guest = GuestInfo {
        id: Uuid::new_v4().to_string(),
        name: clean_name(name),
        scope: invitation.scope.clone(),
        write: invitation.write,
        address: addr.to_string(),
    };
    ctx.net.add_guest(guest.clone());
    let _ = ctx.app.emit("guests-changed", ());

    let result = serve(&mut chan, &ctx, &guest).await;

    ctx.net.remove_guest(&guest.id);
    ctx.locks.release_all(&guest.name);
    let _ = ctx.app.emit("guests-changed", ());
    let _ = ctx.app.emit("locks-changed", ());
    result
}

async fn serve(chan: &mut SecureChannel, ctx: &HostCtx, guest: &GuestInfo) -> AppResult<()> {
    chan.send(&Response::Welcome {
        host_name: ctx.net.host_name.clone(),
        write: guest.write,
    })
    .await?;

    loop {
        let req: Request = match chan.recv().await {
            Ok(req) => req,
            Err(_) => return Ok(()),
        };
        let resp = match req {
            Request::Bye => return Ok(()),
            Request::Hello { .. } => Response::Error {
                message: "Déjà connecté".into(),
            },
            other => match answer(ctx, guest, other) {
                Ok(resp) => resp,
                Err(e) => Response::Error {
                    message: e.to_string(),
                },
            },
        };
        chan.send(&resp).await?;
    }
}

fn require_write(guest: &GuestInfo) -> AppResult<()> {
    if guest.write {
        Ok(())
    } else {
        Err(AppError::ReadOnly)
    }
}

fn answer(ctx: &HostCtx, guest: &GuestInfo, req: Request) -> AppResult<Response> {
    match req {
        Request::ListDir { path } => {
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            let mut entries = browser::list_dir(&ctx.root, &host_path)?;
            for entry in entries.iter_mut() {
                entry.locked_by = ctx.locks.owner(&entry.path);
                entry.path = strip_scope(&guest.scope, &entry.path);
            }
            Ok(Response::Entries { entries })
        }
        Request::Properties { path } => {
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            let mut props = properties_cmds::collect(&ctx.root, &ctx.locks, &host_path)?;
            props.path = path;
            Ok(Response::Props { props })
        }
        Request::Lock { path } => {
            require_write(guest)?;
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            ctx.locks.lock(&host_path, &guest.name)?;
            let _ = ctx.app.emit("locks-changed", ());
            Ok(Response::Done)
        }
        Request::Unlock { path } => {
            require_write(guest)?;
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            ctx.locks.unlock(&host_path, &guest.name)?;
            let _ = ctx.app.emit("locks-changed", ());
            Ok(Response::Done)
        }
        Request::ReadChunk { path, offset, len } => {
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            let full = browser::resolve(&ctx.root, &host_path)?;
            let (bytes, size) = transfer::read_chunk(&full, offset, len as usize)?;
            let eof = offset + bytes.len() as u64 >= size;
            Ok(Response::Chunk {
                data: B64.encode(&bytes),
                size,
                eof,
            })
        }
        Request::WriteChunk {
            path,
            offset,
            data,
            last,
            base_modified,
        } => {
            require_write(guest)?;
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            if ctx.locks.owner(&host_path).as_deref() != Some(guest.name.as_str()) {
                return Err(AppError::Remote(
                    "Verrouillez le fichier avant d'envoyer vos modifications".into(),
                ));
            }
            let full = browser::resolve(&ctx.root, &host_path)?;
            if !full.is_file() {
                return Err(AppError::InvalidPath);
            }
            let bytes = B64
                .decode(data)
                .map_err(|_| AppError::Net("données invalides".into()))?;
            if bytes.len() > MAX_CHUNK {
                return Err(AppError::Net("bloc trop volumineux".into()));
            }
            transfer::write_chunk(&full, offset, &bytes, last, base_modified)?;
            if last {
                let _ = ctx.app.emit("locks-changed", ());
            }
            Ok(Response::Done)
        }
        Request::Hello { .. } | Request::Bye => Ok(Response::Done),
    }
}
