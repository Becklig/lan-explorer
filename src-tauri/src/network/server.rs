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
use super::protocol::{PairingGrant, Request, Response};
use super::session::{GuestInfo, NetState};
use super::transport::{
    accept_pin_handshake, accept_resume_handshake, parse_resume, read_first_frame, SecureChannel,
    MODE_PIN, MODE_RESUME,
};
use super::trust::{key_from_hex, now_secs, to_hex, TrustStore, TrustedDevice};
use crate::backup::store::{BlobStore, Kind};
use crate::backup::vault;
use crate::commands::fs_cmds::LOCAL_OWNER;
use crate::commands::properties_cmds;
use crate::crypto::keys::random32;
use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::fs::transfer::{self, MAX_CHUNK};
use crate::locking::LockManager;

/// Taille maximale d'un blob du Coffre-fort (une trame réseau est limitée à 16 Mo en base64).
const MAX_BLOB: usize = 12 * 1024 * 1024;
/// Nombre de noms renvoyés par page pour `VaultList`.
const VAULT_PAGE: usize = 5000;

pub struct HostCtx {
    pub root: PathBuf,
    pub locks: Arc<LockManager>,
    pub net: Arc<NetState>,
    pub trust: Arc<TrustStore>,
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

/// Résultat d'une authentification réussie (par PIN ou par clé mémorisée).
struct Auth {
    chan: SecureChannel,
    name: String,
    scope: String,
    write: bool,
    vault: bool,
    quota: u64,
    grant: Option<PairingGrant>,
    device_id: Option<String>,
}

async fn expect_hello(chan: &mut SecureChannel) -> AppResult<String> {
    match chan.recv::<Request>().await? {
        Request::Hello { name } => Ok(name),
        _ => Err(AppError::Net("première requête inattendue".into())),
    }
}

/// Évite les homonymes (les verrous sont attribués par nom) et l'usurpation du nom de l'hôte.
pub(crate) fn unique_name(name: String, connected: &[GuestInfo]) -> String {
    let taken = |candidate: &str| {
        candidate == LOCAL_OWNER || connected.iter().any(|g| g.name == candidate)
    };
    if !taken(&name) {
        return name;
    }
    let mut n = 2;
    loop {
        let candidate = format!("{name} ({n})");
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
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

async fn authenticate(mut stream: TcpStream, ctx: &HostCtx) -> AppResult<Auth> {
    let (mode, payload) = read_first_frame(&mut stream).await?;
    match mode {
        MODE_PIN => {
            // Sans invitation active, la connexion est refusée.
            let Some(invitation) = ctx.net.begin_attempt() else {
                return Err(AppError::BadPin);
            };
            let mut chan = accept_pin_handshake(stream, &payload, &invitation.pin).await?;
            let name = clean_name(expect_hello(&mut chan).await?);

            // PIN correct : l'invitation est consommée.
            ctx.net.clear_invitation();

            let grant = if invitation.remember {
                let device_id = Uuid::new_v4().to_string();
                let key = to_hex(&random32());
                ctx.trust.add(TrustedDevice {
                    device_id: device_id.clone(),
                    name: name.clone(),
                    key: key.clone(),
                    scope: invitation.scope.clone(),
                    write: invitation.write,
                    vault: invitation.vault,
                    quota: invitation.quota,
                    created: now_secs(),
                    last_seen: now_secs(),
                });
                Some(PairingGrant { device_id, key })
            } else {
                None
            };
            let device_id = grant.as_ref().map(|g| g.device_id.clone());

            Ok(Auth {
                chan,
                name,
                scope: invitation.scope,
                write: invitation.write,
                vault: invitation.vault && device_id.is_some(),
                quota: invitation.quota,
                grant,
                device_id,
            })
        }
        MODE_RESUME => {
            let (device_id, nonce_guest) = parse_resume(&payload)?;
            let Some(device) = ctx.trust.get(&device_id) else {
                return Err(AppError::BadPin);
            };
            let key = key_from_hex(&device.key)
                .ok_or_else(|| AppError::Net("clé mémorisée illisible".into()))?;
            let mut chan = accept_resume_handshake(stream, &key, &nonce_guest).await?;
            // Le message de bienvenue ne se déchiffre que si l'invité possède la clé.
            let _guest_name = expect_hello(&mut chan).await?;
            ctx.trust.touch(&device_id);
            Ok(Auth {
                chan,
                name: device.name,
                scope: device.scope,
                write: device.write,
                vault: device.vault,
                quota: device.quota,
                grant: None,
                device_id: Some(device_id),
            })
        }
        _ => Err(AppError::Net("mode de connexion inconnu".into())),
    }
}

async fn handle(stream: TcpStream, addr: SocketAddr, ctx: Arc<HostCtx>) -> AppResult<()> {
    let auth = match tokio::time::timeout(Duration::from_secs(15), authenticate(stream, &ctx)).await {
        Ok(result) => result?,
        Err(_) => return Err(AppError::Net("authentification trop longue".into())),
    };
    let Auth {
        mut chan,
        name,
        scope,
        write,
        vault,
        quota,
        grant,
        device_id,
    } = auth;

    let name = unique_name(name, &ctx.net.list_guests());
    let guest = GuestInfo {
        id: Uuid::new_v4().to_string(),
        name,
        scope,
        write,
        address: addr.to_string(),
        device_id,
        vault,
        quota,
    };
    ctx.net.add_guest(guest.clone());
    let _ = ctx.app.emit("guests-changed", ());
    let _ = ctx.app.emit("guest-joined", guest.name.clone());

    let result = serve(&mut chan, &ctx, &guest, grant).await;

    ctx.net.remove_guest(&guest.id);
    ctx.locks.release_all(&guest.name);
    let _ = ctx.app.emit("guests-changed", ());
    let _ = ctx.app.emit("guest-left", guest.name.clone());
    let _ = ctx.app.emit("locks-changed", ());
    result
}

/// État propre à une session (espace du Coffre-fort déjà utilisé, calculé à la première demande).
struct SessionState {
    vault_used: Option<u64>,
}

impl SessionState {
    fn used(&mut self, device_id: &str) -> AppResult<u64> {
        if let Some(used) = self.vault_used {
            return Ok(used);
        }
        let used = vault::dir_size(&vault::vault_root(device_id)?);
        self.vault_used = Some(used);
        Ok(used)
    }
}

async fn serve(
    chan: &mut SecureChannel,
    ctx: &HostCtx,
    guest: &GuestInfo,
    grant: Option<PairingGrant>,
) -> AppResult<()> {
    chan.send(&Response::Welcome {
        host_id: ctx.net.host_id.clone(),
        host_name: ctx.net.host_name.clone(),
        write: guest.write,
        pairing: grant,
    })
    .await?;

    let mut session = SessionState { vault_used: None };

    loop {
        let req: Request = match chan.recv().await {
            Ok(req) => req,
            Err(_) => return Ok(()),
        };

        // Un appareil révoqué perd l'accès dès sa prochaine requête ; les droits modifiés
        // par l'hôte s'appliquent immédiatement.
        let mut current = guest.clone();
        if let Some(id) = &guest.device_id {
            match ctx.trust.get(id) {
                None => {
                    let _ = chan
                        .send(&Response::Error {
                            message: "Accès révoqué par l'hôte".into(),
                        })
                        .await;
                    return Ok(());
                }
                Some(device) => {
                    current.write = device.write;
                    current.vault = device.vault;
                    current.quota = device.quota;
                }
            }
        }

        let resp = match req {
            Request::Bye => return Ok(()),
            Request::Hello { .. } => Response::Error {
                message: "Déjà connecté".into(),
            },
            other => match answer(ctx, &current, &mut session, other) {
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

/// Le Coffre-fort exige une autorisation explicite et un appareil mémorisé.
fn require_vault(guest: &GuestInfo) -> AppResult<&str> {
    match (&guest.device_id, guest.vault) {
        (Some(id), true) => Ok(id.as_str()),
        _ => Err(AppError::Remote(
            "Le Coffre-fort n'est pas autorisé par cet hôte pour votre appareil".into(),
        )),
    }
}

fn parse_kind(kind: &str) -> AppResult<Kind> {
    match kind {
        "chunk" => Ok(Kind::Chunk),
        "snapshot" => Ok(Kind::Snapshot),
        _ => Err(AppError::InvalidPath),
    }
}

fn answer(
    ctx: &HostCtx,
    guest: &GuestInfo,
    session: &mut SessionState,
    req: Request,
) -> AppResult<Response> {
    match req {
        Request::ListDir { path } => {
            let host_path = to_host_path(&ctx.root, &guest.scope, &path)?;
            let mut entries = browser::list_dir(&ctx.root, &host_path)?;
            // Les invités ne voient pas les fichiers cachés.
            entries.retain(|e| !e.hidden);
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
                let _ = ctx
                    .app
                    .emit("file-updated", format!("{} a modifié {}", guest.name, path));
            }
            Ok(Response::Done)
        }

        // ------------------------------------------------------------ Coffre-fort
        Request::VaultUsage => {
            let device = require_vault(guest)?;
            let used = session.used(device)?;
            Ok(Response::Usage {
                used,
                quota: guest.quota,
            })
        }
        Request::VaultHas { repo, kind, name } => {
            let device = require_vault(guest)?;
            let store = vault::repo_store(device, &repo)?;
            Ok(Response::Flag {
                value: store.has(parse_kind(&kind)?, &name)?,
            })
        }
        Request::VaultPut {
            repo,
            kind,
            name,
            data,
        } => {
            let device = require_vault(guest)?;
            let store = vault::repo_store(device, &repo)?;
            let kind = parse_kind(&kind)?;
            let bytes = B64
                .decode(data)
                .map_err(|_| AppError::Net("données invalides".into()))?;
            if bytes.len() > MAX_BLOB {
                return Err(AppError::Net("blob trop volumineux".into()));
            }
            let used = session.used(device)?;
            if used + bytes.len() as u64 > guest.quota {
                return Err(AppError::Remote("Quota du Coffre-fort dépassé".into()));
            }
            let existed = store.has(kind, &name)?;
            store.put(kind, &name, &bytes)?;
            if !existed {
                session.vault_used = Some(used + bytes.len() as u64);
            }
            Ok(Response::Done)
        }
        Request::VaultGet { repo, kind, name } => {
            let device = require_vault(guest)?;
            let store = vault::repo_store(device, &repo)?;
            let bytes = store.get(parse_kind(&kind)?, &name)?;
            Ok(Response::Blob {
                data: B64.encode(&bytes),
            })
        }
        Request::VaultList { repo, kind, after } => {
            let device = require_vault(guest)?;
            let store = vault::repo_store(device, &repo)?;
            let mut names = store.list(parse_kind(&kind)?)?;
            names.sort();
            if let Some(after) = after {
                names.retain(|n| n.as_str() > after.as_str());
            }
            let more = names.len() > VAULT_PAGE;
            names.truncate(VAULT_PAGE);
            Ok(Response::Names { names, more })
        }
        Request::VaultDelete { repo, kind, name } => {
            let device = require_vault(guest)?;
            let store = vault::repo_store(device, &repo)?;
            let kind = parse_kind(&kind)?;
            let size = store.size(kind, &name).unwrap_or(0);
            store.delete(kind, &name)?;
            if let Some(used) = session.vault_used {
                session.vault_used = Some(used.saturating_sub(size));
            }
            Ok(Response::Done)
        }
        Request::VaultDeleteRepo { repo } => {
            let device = require_vault(guest)?;
            let dir = vault::repo_dir(device, &repo)?;
            let _ = std::fs::remove_dir_all(dir);
            session.vault_used = None;
            Ok(Response::Done)
        }
        Request::Hello { .. } | Request::Bye => Ok(Response::Done),
    }
}
