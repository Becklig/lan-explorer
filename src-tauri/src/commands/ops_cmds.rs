//! Création, envoi et suppression de fichiers et dossiers, sur le disque local (hôte) ou sur
//! celui d'un hôte distant (invité), et gestion des demandes de suppression.
use std::path::PathBuf;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tauri::{AppHandle, State};

use super::file_cmds::emit_transfer;
use super::fs_cmds::{remote_call, LOCAL_OWNER};
use crate::activity::{ActivityEvent, HOST_ACTOR};
use crate::error::{AppError, AppResult};
use crate::fs::transfer::{read_full, MAX_CHUNK};
use crate::fs::{browser, opener, ops};
use crate::network::control::PendingDelete;
use crate::network::protocol::Request;
use crate::state::AppState;

#[tauri::command]
pub async fn create_folder(
    state: State<'_, AppState>,
    parent: String,
    name: String,
    session: Option<String>,
) -> AppResult<()> {
    if let Some(id) = session {
        remote_call(&state, &id, Request::Mkdir { parent, name }).await?;
        return Ok(());
    }
    let (rel, full) = ops::new_child(&state.root, &parent, &name, true)?;
    std::fs::create_dir(&full)?;
    state.journal.record(HOST_ACTOR, "mkdir", &rel, true);
    Ok(())
}

/// Crée un fichier vide.
#[tauri::command]
pub async fn create_file(
    state: State<'_, AppState>,
    parent: String,
    name: String,
    session: Option<String>,
) -> AppResult<()> {
    if let Some(id) = session {
        remote_call(
            &state,
            &id,
            Request::PutChunk {
                parent,
                name,
                offset: 0,
                data: String::new(),
                last: true,
            },
        )
        .await?;
        return Ok(());
    }
    let (rel, full) = ops::new_child(&state.root, &parent, &name, true)?;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&full)?;
    state.journal.record(HOST_ACTOR, "create", &rel, false);
    Ok(())
}

/// Supprime un élément : sur l'hôte distant (soumis à son autorisation) ou sur le disque local.
/// Dans les deux cas, l'élément est déplacé dans la corbeille de l'hôte.
#[tauri::command]
pub async fn delete_entry(
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<()> {
    if let Some(id) = session {
        remote_call(&state, &id, Request::Delete { path }).await?;
        return Ok(());
    }
    if path.is_empty() {
        return Err(AppError::Remote(
            "Impossible de supprimer le dossier partagé lui-même".into(),
        ));
    }
    let full = browser::resolve(&state.root, &path)?;
    if full == state.root {
        return Err(AppError::InvalidPath);
    }
    if let Some(owner) = state.locks.locked_by_other(&path, LOCAL_OWNER) {
        return Err(AppError::Remote(format!(
            "Verrouillé par {owner} : suppression impossible"
        )));
    }
    let is_dir = full.is_dir();
    ops::move_to_trash(&state.root, &full, &path, HOST_ACTOR)?;
    state.locks.remove_under(&path);
    state.journal.record(HOST_ACTOR, "delete", &path, is_dir);
    Ok(())
}

/// Envoie un fichier de CE PC dans le dossier `parent` du disque d'un hôte.
#[tauri::command]
pub async fn upload_file(
    app: AppHandle,
    state: State<'_, AppState>,
    local_path: String,
    parent: String,
    session: String,
) -> AppResult<()> {
    let path = PathBuf::from(&local_path);
    let meta = std::fs::metadata(&path)
        .map_err(|_| AppError::Remote("Fichier introuvable".into()))?;
    if !meta.is_file() {
        return Err(AppError::Remote(
            "Seuls les fichiers peuvent être envoyés (pas les dossiers)".into(),
        ));
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or(AppError::InvalidPath)?;
    let total = meta.len();
    let mut file = std::fs::File::open(&path)?;
    let mut offset = 0u64;

    loop {
        let mut buf = vec![0u8; MAX_CHUNK];
        let n = read_full(&mut file, &mut buf)?;
        buf.truncate(n);
        let last = offset + n as u64 >= total;
        if n == 0 && !last {
            return Err(AppError::Remote("Le fichier a changé pendant l'envoi".into()));
        }
        remote_call(
            &state,
            &session,
            Request::PutChunk {
                parent: parent.clone(),
                name: name.clone(),
                offset,
                data: B64.encode(&buf),
                last,
            },
        )
        .await?;
        offset += n as u64;
        emit_transfer(&app, &name, "upload", offset.min(total), total);
        if last {
            break;
        }
    }
    Ok(())
}

/// Ouvre la corbeille de cet ordinateur (éléments supprimés par les invités ou par l'hôte).
#[tauri::command]
pub fn open_trash(state: State<'_, AppState>) -> AppResult<String> {
    let dir = ops::trash_dir(&state.root);
    std::fs::create_dir_all(&dir)?;
    opener::open_with_system(&dir)?;
    Ok(dir.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn list_pending_deletes(state: State<'_, AppState>) -> Vec<PendingDelete> {
    state.control.list_pending()
}

/// Réponse de l'hôte à une demande de suppression d'un invité.
#[tauri::command]
pub fn answer_delete(state: State<'_, AppState>, request_id: String, allow: bool) -> bool {
    state.control.answer(&request_id, allow)
}

#[tauri::command]
pub fn recent_activity(state: State<'_, AppState>, limit: Option<usize>) -> Vec<ActivityEvent> {
    state.journal.recent(limit.unwrap_or(40).min(200))
}
