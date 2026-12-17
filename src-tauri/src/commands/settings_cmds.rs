use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;

use crate::config::settings::Settings;
use crate::error::{AppError, AppResult};
use crate::state::{data_dir, home_dir, resolve_host_name, resolve_root, AppState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsInfo {
    /// Dossier partagé actuellement utilisé.
    pub root: String,
    pub saved_root: Option<String>,
    pub default_root: String,
    pub host_name: String,
    pub saved_host_name: Option<String>,
    /// Les réglages enregistrés diffèrent de ceux en cours : relancer l'application.
    pub restart_needed: bool,
    pub data_dir: String,
    pub port: u16,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderItem {
    pub name: String,
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderListing {
    pub path: String,
    pub parent: Option<String>,
    pub dirs: Vec<FolderItem>,
}

fn info(state: &AppState) -> SettingsInfo {
    let saved = Settings::load(&data_dir());
    let restart_needed =
        resolve_root(&saved) != state.root || resolve_host_name(&saved) != state.net.host_name;
    SettingsInfo {
        root: state.root.to_string_lossy().into_owned(),
        saved_root: saved.root.clone(),
        default_root: home_dir().to_string_lossy().into_owned(),
        host_name: state.net.host_name.clone(),
        saved_host_name: saved.host_name.clone(),
        restart_needed,
        data_dir: data_dir().to_string_lossy().into_owned(),
        port: state.net.port(),
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> SettingsInfo {
    info(&state)
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    root: String,
    host_name: String,
) -> AppResult<SettingsInfo> {
    let mut settings = Settings::load(&data_dir());

    let root = root.trim();
    if root.is_empty() {
        settings.root = None;
    } else {
        let path = Path::new(root)
            .canonicalize()
            .map_err(|_| AppError::Remote("Dossier introuvable".into()))?;
        if !path.is_dir() {
            return Err(AppError::Remote("Ce chemin n'est pas un dossier".into()));
        }
        if path.parent().is_none() {
            return Err(AppError::Remote(
                "Choisissez un dossier précis plutôt que la racine du disque".into(),
            ));
        }
        settings.root = Some(path.to_string_lossy().into_owned());
    }

    let name: String = host_name.trim().chars().take(40).collect();
    settings.host_name = if name.is_empty() { None } else { Some(name) };

    settings.save(&data_dir())?;
    Ok(info(&state))
}

/// Liste les sous-dossiers d'un dossier du disque (sélecteur de dossier des réglages).
#[tauri::command]
pub async fn browse_folders(path: Option<String>) -> AppResult<FolderListing> {
    let start = match path {
        Some(p) if !p.trim().is_empty() => PathBuf::from(p),
        _ => home_dir(),
    };
    let dir = start
        .canonicalize()
        .map_err(|_| AppError::Remote("Dossier introuvable".into()))?;

    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(&dir)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let entry_path = entry.path();
        if entry_path.is_dir() {
            dirs.push(FolderItem {
                name,
                path: entry_path.to_string_lossy().into_owned(),
            });
        }
    }
    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    Ok(FolderListing {
        path: dir.to_string_lossy().into_owned(),
        parent: dir.parent().map(|p| p.to_string_lossy().into_owned()),
        dirs,
    })
}
