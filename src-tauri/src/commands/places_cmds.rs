use tauri::State;

use super::fs_cmds::remote_call;
use crate::config::settings::Settings;
use crate::error::{AppError, AppResult};
use crate::fs::places::{self, Place};
use crate::network::protocol::{Request, Response};
use crate::state::{data_dir, AppState};

/// Dossiers principaux et disques, de ce PC ou de l'hôte d'une session.
#[tauri::command]
pub async fn list_places(
    state: State<'_, AppState>,
    session: Option<String>,
) -> AppResult<Vec<Place>> {
    if let Some(id) = session {
        return match remote_call(&state, &id, Request::Places).await? {
            Response::Places { places } => Ok(places),
            _ => Err(AppError::Remote("Réponse inattendue de l'hôte".into())),
        };
    }
    let shared = Settings::load(&data_dir()).shared_drives;
    Ok(places::list_places(&state.root, &shared, false))
}

/// Partage (ou non) un disque avec les invités ayant accès à tout le disque hôte.
#[tauri::command]
pub fn set_drive_shared(drive_id: String, shared: bool) -> AppResult<()> {
    let mut settings = Settings::load(&data_dir());
    settings.shared_drives.retain(|d| d != &drive_id);
    if shared {
        if places::volume_base(&drive_id).is_none() {
            return Err(AppError::Remote("Disque introuvable".into()));
        }
        settings.shared_drives.push(drive_id);
    }
    settings.save(&data_dir())?;
    Ok(())
}
