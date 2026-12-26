use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tauri::{AppHandle, Emitter};
use tokio::net::{TcpListener, TcpStream};
use uuid::Uuid;

use super::control::HostControl;
use super::permissions::{strip_scope, to_host_path};
use super::protocol::{PairingGrant, Request, Response};
use super::session::{GuestInfo, NetState};
use super::transport::{
    accept_pin_handshake, accept_resume_handshake, parse_resume, read_first_frame, SecureChannel,
    MODE_PIN, MODE_RESUME,
};
use super::trust::{key_from_hex, now_secs, to_hex, TrustStore, TrustedDevice};
use crate::activity::Journal;
use crate::commands::fs_cmds::LOCAL_OWNER;
use crate::commands::properties_cmds;
use crate::crypto::keys::random32;
use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::fs::ops;
use crate::fs::places;
use crate::config::settings::Settings;
use crate::state::data_dir;
use crate::fs::transfer::{self, MAX_CHUNK};
use crate::locking::LockManager;

pub struct HostCtx {
    pub root: PathBuf,
    pub locks: Arc<LockManager>,
    pub net: Arc<NetState>,
    pub trust: Arc<TrustStore>,
    pub journal: Arc<Journal>,
    pub control: Arc<HostControl>,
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
    delete: String,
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
                    delete: invitation.delete.clone(),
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
                delete: invitation.delete,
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
                delete: device.delete,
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
        delete,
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
        delete,
        since: now_secs(),
    };
    ctx.net.add_guest(guest.clone());
    let _ = ctx.app.emit("guests-changed", ());
    let _ = ctx.app.emit("guest-joined", guest.name.clone());

    let result = serve(&mut chan, &ctx, &guest, grant).await;

    ctx.net.remove_guest(&guest.id);
    ctx.control.forget(&guest.id);
    ctx.locks.release_all(&guest.name);
    let _ = ctx.app.emit("guests-changed", ());
    let _ = ctx.app.emit("guest-left", guest.name.clone());
    let _ = ctx.app.emit("locks-changed", ());
    result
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

    loop {
        let req: Request = match chan.recv().await {
            Ok(req) => req,
            Err(_) => return Ok(()),
        };

        // Déconnexion demandée par l'hôte.
        if ctx.control.is_kicked(&guest.id) {
            let _ = chan
                .send(&Response::Error {
                    message: "Vous avez été déconnecté par l'hôte".into(),
                })
                .await;
            return Ok(());
        }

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
                    current.delete = device.delete.clone();
                    current.scope = device.scope.clone();
                }
            }
        }

        let resp = match req {
            Request::Bye => return Ok(()),
            Request::Hello { .. } => Response::Error {
                message: "Déjà connecté".into(),
            },
            Request::Delete { path } => match handle_delete(ctx, &current, &path).await {
                Ok(()) => Response::Done,
                Err(e) => Response::Error {
                    message: e.to_string(),
                },
            },
            other => match answer(ctx, &current, other) {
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

/// Suppression demandée par un invité : droits, verrous, autorisation de l'hôte, puis
/// déplacement dans la corbeille (jamais d'effacement définitif).
async fn handle_delete(ctx: &HostCtx, guest: &GuestInfo, path: &str) -> AppResult<()> {
    require_write(guest)?;
    if guest.delete == "deny" {
        return Err(AppError::Remote(
            "La suppression est désactivée pour votre appareil".into(),
        ));
    }
    if path.is_empty() || matches!(places::split_volume(path), Some((_, ""))) {
        return Err(AppError::Remote(
            "Impossible de supprimer le dossier racine de votre accès".into(),
        ));
    }
    let host_path = to_host_path(&ctx.root, &guest.scope, path)?;
    let full = browser::resolve(&ctx.root, &host_path)?;
    let is_dir = full.is_dir();

    if let Some(owner) = ctx.locks.locked_by_other(&host_path, &guest.name) {
        return Err(AppError::Remote(format!(
            "Verrouillé par {owner} : suppression impossible"
        )));
    }

    if guest.delete != "allow" {
        let approved = ctx
            .control
            .request_delete(&ctx.app, &guest.name, &host_path, is_dir)
            .await;
        if !approved {
            return Err(AppError::Remote("Suppression refusée par l'hôte".into()));
        }
    }

    // L'élément a pu changer pendant l'attente de la réponse.
    let full = browser::resolve(&ctx.root, &host_path)?;
    ops::move_to_trash(&ctx.root, &full, &host_path, &guest.name)?;
    ctx.locks.remove_under(&host_path);
    ctx.journal.record(&guest.name, "delete", &host_path, is_dir);
    let _ = ctx.app.emit("locks-changed", ());
    let _ = ctx
        .app
        .emit("file-updated", format!("{} a supprimé {}", guest.name, host_path));
    Ok(())
}

fn answer(ctx: &HostCtx, guest: &GuestInfo, req: Request) -> AppResult<Response> {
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
            let mut props =
                properties_cmds::collect(&ctx.root, &ctx.locks, &ctx.journal, &host_path)?;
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
                ctx.journal.record(&guest.name, "modify", &host_path, false);
                let _ = ctx.app.emit("locks-changed", ());
                let _ = ctx
                    .app
                    .emit("file-updated", format!("{} a modifié {}", guest.name, host_path));
            }
            Ok(Response::Done)
        }
        Request::Mkdir { parent, name } => {
            require_write(guest)?;
            let parent_rel = to_host_path(&ctx.root, &guest.scope, &parent)?;
            let (rel, full) = ops::new_child(&ctx.root, &parent_rel, &name, true)?;
            std::fs::create_dir(&full)?;
            ctx.journal.record(&guest.name, "mkdir", &rel, true);
            let _ = ctx.app.emit("locks-changed", ());
            let _ = ctx
                .app
                .emit("file-updated", format!("{} a créé le dossier {}", guest.name, rel));
            Ok(Response::Done)
        }
        Request::PutChunk {
            parent,
            name,
            offset,
            data,
            last,
        } => {
            require_write(guest)?;
            let parent_rel = to_host_path(&ctx.root, &guest.scope, &parent)?;
            // Le nom ne doit pas exister au premier bloc ; ensuite seul le fichier temporaire existe.
            let (rel, full) = ops::new_child(&ctx.root, &parent_rel, &name, offset == 0)?;
            let bytes = B64
                .decode(data)
                .map_err(|_| AppError::Net("données invalides".into()))?;
            if bytes.len() > MAX_CHUNK {
                return Err(AppError::Net("bloc trop volumineux".into()));
            }
            transfer::write_chunk(&full, offset, &bytes, last, None)?;
            if last {
                ctx.journal.record(&guest.name, "create", &rel, false);
                let _ = ctx.app.emit("locks-changed", ());
                let _ = ctx
                    .app
                    .emit("file-updated", format!("{} a ajouté {}", guest.name, rel));
            }
            Ok(Response::Done)
        }
        Request::Places => {
            // Un invité limité à un dossier ne voit ni raccourcis ni disques.
            let list = if guest.scope.is_empty() {
                let shared = Settings::load(&data_dir()).shared_drives;
                places::list_places(&ctx.root, &shared, true)
            } else {
                Vec::new()
            };
            Ok(Response::Places { places: list })
        }
        // La suppression est traitée à part (elle peut attendre la réponse de l'hôte).
        Request::Delete { .. } => Err(AppError::Net("requête de suppression inattendue".into())),
        Request::Hello { .. } | Request::Bye => Ok(Response::Done),
    }
}
