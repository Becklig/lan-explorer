use serde::Serialize;
use tauri::State;

use crate::error::AppResult;
use crate::fs::browser;
use crate::fs::metadata::{kind_of, to_secs};
use crate::state::AppState;

#[derive(Serialize)]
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

#[tauri::command(async)]
pub fn file_properties(state: State<'_, AppState>, path: String) -> AppResult<Properties> {
    let full = browser::resolve(&state.root, &path)?;
    let meta = std::fs::metadata(&full)?;

    let name = if path.is_empty() {
        "Disque Hôte".to_string()
    } else {
        full.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone())
    };
    let is_dir = meta.is_dir();

    Ok(Properties {
        hidden: name.starts_with('.'),
        kind: kind_of(&name, is_dir),
        locked_by: state.locks.owner(&path),
        size: if is_dir { 0 } else { meta.len() },
        created: meta.created().ok().and_then(to_secs),
        modified: meta.modified().ok().and_then(to_secs),
        readonly: meta.permissions().readonly(),
        name,
        path,
        is_dir,
    })
}
