use std::sync::Arc;

use serde::Serialize;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::network::session::{GuestInfo, RemoteSummary};
use crate::network::{client, invitation, DEFAULT_PORT};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: String,
    pub name: String,
    pub address: String,
    pub state: String,
    pub session_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvitationInfo {
    pub pin: String,
    pub address: String,
    pub qr_svg: Option<String>,
    pub expires_in_secs: u64,
}

/// Hôtes détectés sur le réseau local (mDNS), sauf ce PC.
#[tauri::command]
pub fn discover_sessions(state: State<'_, AppState>) -> Vec<SessionInfo> {
    let remotes = state.net.list_remotes();
    let mut list: Vec<SessionInfo> = state
        .net
        .list_discovered()
        .into_iter()
        .filter(|h| h.id != state.net.host_id)
        .map(|h| {
            let connected = remotes.iter().find(|r| r.address == h.address);
            let label = if connected.is_some() {
                "connected"
            } else {
                "available"
            };
            SessionInfo {
                id: h.id,
                name: h.name,
                address: h.address.clone(),
                state: label.to_string(),
                session_id: connected.map(|r| r.id.clone()),
            }
        })
        .collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

#[tauri::command]
pub async fn join_session(
    state: State<'_, AppState>,
    address: String,
    pin: String,
) -> AppResult<RemoteSummary> {
    let mut address = address.trim().to_string();
    let pin: String = pin.chars().filter(|c| c.is_ascii_digit()).collect();

    if pin.len() != 6 {
        return Err(AppError::Remote("Le code PIN comporte 6 chiffres".into()));
    }
    if address.is_empty() {
        return Err(AppError::Remote(
            "Choisissez une session ou saisissez son adresse (ex. 192.168.1.10:47474)".into(),
        ));
    }
    if !address.contains(':') {
        address = format!("{address}:{DEFAULT_PORT}");
    }

    let session = client::connect(&address, &pin, &state.net.host_name).await?;
    let summary = session.summary();
    state.net.add_remote(Arc::new(session));
    Ok(summary)
}

#[tauri::command]
pub fn list_connected(state: State<'_, AppState>) -> Vec<RemoteSummary> {
    state.net.list_remotes()
}

#[tauri::command]
pub async fn leave_session(state: State<'_, AppState>, id: String) -> AppResult<()> {
    if let Some(session) = state.net.remove_remote(&id) {
        session.close().await;
    }
    Ok(())
}

/// Crée une invitation (PIN + QR). `scope` = dossier accessible, vide pour tout le disque.
#[tauri::command]
pub fn create_invitation(
    state: State<'_, AppState>,
    scope: String,
    write: bool,
) -> AppResult<InvitationInfo> {
    let scope = scope.trim_matches('/').to_string();
    let full = browser::resolve(&state.root, &scope)?;
    if !full.is_dir() {
        return Err(AppError::InvalidPath);
    }

    let inv = invitation::new_invitation(scope, write);
    let pin = inv.pin.clone();
    state.net.set_invitation(inv);

    let ip = invitation::local_ip().unwrap_or_else(|| "?".to_string());
    let address = format!("{}:{}", ip, state.net.port());
    let qr_svg = invitation::qr_svg(&format!("lanexplorer://{address}?pin={pin}"));

    Ok(InvitationInfo {
        pin,
        address,
        qr_svg,
        expires_in_secs: invitation::INVITATION_TTL.as_secs(),
    })
}

#[tauri::command]
pub fn cancel_invitation(state: State<'_, AppState>) {
    state.net.clear_invitation();
}

#[tauri::command]
pub fn list_guests(state: State<'_, AppState>) -> Vec<GuestInfo> {
    state.net.list_guests()
}
