use tauri::State;

use crate::error::AppResult;
use crate::fs::browser::{self, FileEntry};
use crate::state::AppState;

/// Participant local tant que les sessions réseau n'existent pas.
const LOCAL_OWNER: &str = "Moi (hôte)";

#[tauri::command]
pub fn get_root(state: State<'_, AppState>) -> String {
    state.root.to_string_lossy().into_owned()
}

#[tauri::command(async)]
pub fn list_dir(state: State<'_, AppState>, path: String) -> AppResult<Vec<FileEntry>> {
    let mut entries = browser::list_dir(&state.root, &path)?;
    for entry in entries.iter_mut() {
        entry.locked_by = state.locks.owner(&entry.path);
    }
    Ok(entries)
}

#[tauri::command]
pub fn lock_file(state: State<'_, AppState>, path: String) -> AppResult<()> {
    browser::resolve(&state.root, &path)?;
    state.locks.lock(&path, LOCAL_OWNER)
}

#[tauri::command]
pub fn unlock_file(state: State<'_, AppState>, path: String) -> AppResult<()> {
    state.locks.unlock(&path, LOCAL_OWNER)
}
