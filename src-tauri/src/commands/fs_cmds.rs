use tauri::State;

use crate::error::{AppError, AppResult};
use crate::fs::browser::{self, FileEntry};
use crate::network::protocol::{Request, Response};
use crate::state::AppState;

/// Participant local (l'hôte lui-même).
pub const LOCAL_OWNER: &str = "Moi (hôte)";

/// Envoie une requête à l'hôte d'une session distante.
pub async fn remote_call(state: &AppState, id: &str, req: Request) -> AppResult<Response> {
    let session = state
        .net
        .get_remote(id)
        .ok_or_else(|| AppError::Remote("Session introuvable ou fermée".into()))?;
    let reply = match session.request(&req).await {
        Ok(reply) => reply,
        Err(_) => {
            state.net.remove_remote(id);
            return Err(AppError::Remote("Connexion perdue avec l'hôte".into()));
        }
    };
    match reply {
        Response::Error { message } => Err(AppError::Remote(message)),
        other => Ok(other),
    }
}

#[tauri::command]
pub fn get_root(state: State<'_, AppState>) -> String {
    state.root.to_string_lossy().into_owned()
}

#[tauri::command]
pub async fn list_dir(
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<Vec<FileEntry>> {
    if let Some(id) = session {
        return match remote_call(&state, &id, Request::ListDir { path }).await? {
            Response::Entries { entries } => Ok(entries),
            _ => Err(AppError::Remote("Réponse inattendue de l'hôte".into())),
        };
    }
    let mut entries = browser::list_dir(&state.root, &path)?;
    for entry in entries.iter_mut() {
        entry.locked_by = state.locks.owner(&entry.path);
    }
    Ok(entries)
}

#[tauri::command]
pub async fn lock_file(
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<()> {
    if let Some(id) = session {
        remote_call(&state, &id, Request::Lock { path }).await?;
        return Ok(());
    }
    browser::resolve(&state.root, &path)?;
    state.locks.lock(&path, LOCAL_OWNER)
}

#[tauri::command]
pub async fn unlock_file(
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<()> {
    if let Some(id) = session {
        remote_call(&state, &id, Request::Unlock { path }).await?;
        return Ok(());
    }
    state.locks.unlock(&path, LOCAL_OWNER)
}
