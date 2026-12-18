use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use super::fs_cmds::{remote_call, LOCAL_OWNER};
use crate::cache::lru;
use crate::error::{AppError, AppResult};
use crate::fs::{browser, opener, transfer};
use crate::network::protocol::{Request, Response};
use crate::state::AppState;

const CHUNK: usize = transfer::MAX_CHUNK;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenResult {
    pub from_cache: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheInfo {
    pub size: u64,
    pub limit: u64,
}

pub fn cache_root(app: &AppHandle) -> AppResult<PathBuf> {
    let base = app
        .path()
        .app_cache_dir()
        .map_err(|e| AppError::Net(e.to_string()))?;
    Ok(base.join("remote"))
}

fn unexpected() -> AppError {
    AppError::Remote("Réponse inattendue de l'hôte".into())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransferPayload {
    name: String,
    kind: String,
    done: u64,
    total: u64,
}

pub fn emit_transfer(app: &AppHandle, path: &str, kind: &str, done: u64, total: u64) {
    let _ = app.emit(
        "transfer-progress",
        TransferPayload {
            name: lru::file_name_of(path),
            kind: kind.to_string(),
            done,
            total,
        },
    );
}

/// Types de fichiers qui s'exécutent quand on les « ouvre » : ils ne sont jamais ouverts
/// automatiquement depuis un hôte distant.
fn is_executable(name: &str) -> bool {
    const BLOCKED: &[&str] = &[
        "exe", "bat", "cmd", "com", "msi", "ps1", "vbs", "vbe", "js", "jse", "wsf", "hta", "scr",
        "lnk", "jar", "reg", "dll", "sh", "run", "appimage", "desktop", "command", "app",
    ];
    name.rsplit_once('.')
        .map(|(_, ext)| BLOCKED.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

async fn download_to(
    state: &AppState,
    app: &AppHandle,
    id: &str,
    path: &str,
    part: &Path,
) -> AppResult<()> {
    let mut file = std::fs::File::create(part)?;
    let mut offset = 0u64;
    loop {
        let reply = remote_call(
            state,
            id,
            Request::ReadChunk {
                path: path.to_string(),
                offset,
                len: CHUNK as u32,
            },
        )
        .await?;
        let Response::Chunk { data, size, eof } = reply else {
            return Err(unexpected());
        };
        let bytes = B64
            .decode(data)
            .map_err(|_| AppError::Net("données invalides".into()))?;
        file.write_all(&bytes)?;
        offset += bytes.len() as u64;
        emit_transfer(app, path, "download", offset, size);
        if eof || bytes.is_empty() {
            break;
        }
    }
    file.flush()?;
    Ok(())
}

async fn download(
    state: &AppState,
    app: &AppHandle,
    id: &str,
    path: &str,
    dest: &Path,
) -> AppResult<()> {
    let name = dest
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let part = dest.with_file_name(format!("{name}.part"));

    let result = download_to(state, app, id, path, &part).await;
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
        return result;
    }
    lru::set_readonly(dest, false);
    std::fs::rename(&part, dest)?;
    Ok(())
}

/// Ouvre un fichier avec l'application par défaut. Pour un fichier distant : téléchargement
/// dans le cache si nécessaire. `edit` = verrouiller le fichier et rendre la copie modifiable.
#[tauri::command]
pub async fn open_file(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
    edit: bool,
) -> AppResult<OpenResult> {
    let Some(id) = session else {
        let full = browser::resolve(&state.root, &path)?;
        if full.is_dir() {
            return Err(AppError::InvalidPath);
        }
        if edit {
            state.locks.lock(&path, LOCAL_OWNER)?;
        }
        opener::open_with_system(&full)?;
        return Ok(OpenResult { from_cache: false });
    };

    let props = match remote_call(&state, &id, Request::Properties { path: path.clone() }).await? {
        Response::Props { props } => props,
        _ => return Err(unexpected()),
    };
    if props.is_dir {
        return Err(AppError::InvalidPath);
    }
    if is_executable(&props.name) {
        return Err(AppError::Remote(format!(
            "Ouverture bloquée : « {} » est un fichier exécutable. Ne l'ouvrez pas depuis un hôte \
             distant sauf si vous lui faites entièrement confiance.",
            props.name
        )));
    }
    let session = state
        .net
        .get_remote(&id)
        .ok_or_else(|| AppError::Remote("Session introuvable ou fermée".into()))?;

    let root = cache_root(&app)?;
    let entry = lru::entry_dir(&root, &session.name, &path);
    let name = lru::file_name_of(&path);
    let dest = entry.join(&name);
    let remote_modified = props.modified.unwrap_or(0);
    let fresh = lru::is_fresh(&entry, &name, remote_modified, props.size);

    if !fresh && lru::is_dirty_entry(&entry) {
        return Err(AppError::Remote(format!(
            "Conflit : votre copie locale contient des modifications non envoyées et le fichier a changé sur l'hôte. Votre copie : {}. Copiez-la ailleurs, puis videz le cache.",
            dest.display()
        )));
    }

    if edit {
        if !session.write {
            return Err(AppError::ReadOnly);
        }
        remote_call(&state, &id, Request::Lock { path: path.clone() }).await?;
    }

    if !fresh {
        std::fs::create_dir_all(&entry)?;
        download(&state, &app, &id, &path, &dest).await?;
        lru::write_base(
            &entry,
            &lru::Base {
                remote_modified,
                remote_size: props.size,
                local_modified: lru::local_mtime(&dest),
            },
        )?;
    }

    // Copie en lecture seule si on n'est pas en mode édition : évite des modifications jamais envoyées.
    lru::set_readonly(&dest, !edit);
    lru::touch(&entry);
    lru::evict(&root, state.cache_limit.load(Ordering::Relaxed), &entry);
    opener::open_with_system(&dest)?;
    Ok(OpenResult { from_cache: fresh })
}

/// Envoie à l'hôte la copie locale modifiée d'un fichier distant (verrou requis).
#[tauri::command]
pub async fn send_changes(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<()> {
    let Some(id) = session else {
        return Err(AppError::Remote(
            "Ce fichier est déjà sur votre disque : rien à envoyer".into(),
        ));
    };
    let remote = state
        .net
        .get_remote(&id)
        .ok_or_else(|| AppError::Remote("Session introuvable ou fermée".into()))?;
    if !remote.write {
        return Err(AppError::ReadOnly);
    }

    let root = cache_root(&app)?;
    let entry = lru::entry_dir(&root, &remote.name, &path);
    let file_path = entry.join(lru::file_name_of(&path));
    let base = lru::read_base(&entry)
        .filter(|_| file_path.is_file())
        .ok_or_else(|| {
            AppError::Remote("Aucune copie locale : ouvrez d'abord le fichier avec « Modifier »".into())
        })?;
    if lru::local_mtime(&file_path) == base.local_modified {
        return Err(AppError::Remote("Aucune modification locale à envoyer".into()));
    }

    let mut file = std::fs::File::open(&file_path)?;
    let total = file.metadata()?.len();
    let mut offset = 0u64;
    loop {
        let mut buf = vec![0u8; CHUNK];
        let n = transfer::read_full(&mut file, &mut buf)?;
        buf.truncate(n);
        let last = offset + n as u64 >= total;
        if n == 0 && !last {
            return Err(AppError::Remote("Le fichier a changé pendant l'envoi".into()));
        }
        remote_call(
            &state,
            &id,
            Request::WriteChunk {
                path: path.clone(),
                offset,
                data: B64.encode(&buf),
                last,
                base_modified: if offset == 0 {
                    Some(base.remote_modified)
                } else {
                    None
                },
            },
        )
        .await?;
        offset += n as u64;
        emit_transfer(&app, &path, "upload", offset.min(total), total);
        if last {
            break;
        }
    }

    // La copie locale devient la nouvelle référence.
    let props = match remote_call(&state, &id, Request::Properties { path: path.clone() }).await? {
        Response::Props { props } => props,
        _ => return Err(unexpected()),
    };
    lru::write_base(
        &entry,
        &lru::Base {
            remote_modified: props.modified.unwrap_or(0),
            remote_size: props.size,
            local_modified: lru::local_mtime(&file_path),
        },
    )?;
    Ok(())
}

#[tauri::command]
pub fn cache_info(app: AppHandle, state: State<'_, AppState>) -> AppResult<CacheInfo> {
    let root = cache_root(&app)?;
    Ok(CacheInfo {
        size: lru::total_size(&root),
        limit: state.cache_limit.load(Ordering::Relaxed),
    })
}

#[tauri::command]
pub fn set_cache_limit(state: State<'_, AppState>, megabytes: u64) {
    state
        .cache_limit
        .store(megabytes.max(16) * 1024 * 1024, Ordering::Relaxed);
}

#[tauri::command]
pub fn clear_cache(app: AppHandle) -> AppResult<()> {
    lru::clear(&cache_root(&app)?);
    Ok(())
}
