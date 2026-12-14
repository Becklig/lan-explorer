use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::State;

use super::fs_cmds::remote_call;
use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::fs::metadata::{kind_of, to_secs};
use crate::locking::LockManager;
use crate::network::protocol::{Request, Response};
use crate::state::AppState;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Properties {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub is_dir: bool,
    pub size: u64,
    pub created: Option<u64>,
    pub modified: Option<u64>,
    pub readonly: bool,
    pub hidden: bool,
    pub locked_by: Option<String>,
}

/// Propriétés d'un fichier du disque local (utilisée aussi par le serveur pour les invités).
pub fn collect(root: &Path, locks: &LockManager, path: &str) -> AppResult<Properties> {
    let full = browser::resolve(root, path)?;
    let meta = std::fs::metadata(&full)?;

    let name = if path.is_empty() {
        "Disque Hôte".to_string()
    } else {
        full.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string())
    };
    let is_dir = meta.is_dir();

    Ok(Properties {
        hidden: name.starts_with('.'),
        kind: kind_of(&name, is_dir),
        locked_by: locks.owner(path),
        size: if is_dir { 0 } else { meta.len() },
        created: meta.created().ok().and_then(to_secs),
        modified: meta.modified().ok().and_then(to_secs),
        readonly: meta.permissions().readonly(),
        name,
        path: path.to_string(),
        is_dir,
    })
}

#[tauri::command]
pub async fn file_properties(
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<Properties> {
    if let Some(id) = session {
        return match remote_call(&state, &id, Request::Properties { path }).await? {
            Response::Props { props } => Ok(props),
            _ => Err(AppError::Remote("Réponse inattendue de l'hôte".into())),
        };
    }
    collect(&state.root, &state.locks, &path)
}
