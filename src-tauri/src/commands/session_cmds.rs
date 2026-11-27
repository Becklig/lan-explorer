use serde::Serialize;

use crate::error::{AppError, AppResult};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: String,
    pub name: String,
    pub address: String,
    pub state: String,
}

/// Phase 2 : découverte mDNS (mdns-sd). Aucune session détectée pour l'instant.
#[tauri::command]
pub fn discover_sessions() -> Vec<SessionInfo> {
    Vec::new()
}

/// Phase 2 : appairage par PIN (SPAKE2) puis connexion QUIC.
#[tauri::command]
pub fn join_session(pin: String) -> AppResult<()> {
    let _ = pin;
    Err(AppError::NotImplemented("Rejoindre une session"))
}
