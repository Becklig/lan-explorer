use std::sync::Arc;

use serde::Serialize;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::network::client::{self, Connected};
use crate::network::invitation;
use crate::network::session::{GuestInfo, RemoteSummary};
use crate::network::trust::{key_from_hex, KnownHost, TrustedInfo};
use crate::network::DEFAULT_PORT;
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
pub struct KnownInfo {
    pub host_id: String,
    pub host_name: String,
    pub address: String,
    pub online: bool,
    pub connected_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvitationInfo {
    pub pin: String,
    pub address: String,
    pub qr_svg: Option<String>,
    pub expires_in_secs: u64,
}

fn with_port(address: &str) -> String {
    let address = address.trim();
    if address.contains(':') {
        address.to_string()
    } else {
        format!("{address}:{DEFAULT_PORT}")
    }
}

/// Hôtes détectés sur le réseau local (mDNS), sauf ce PC et les hôtes déjà mémorisés.
#[tauri::command]
pub fn discover_sessions(state: State<'_, AppState>) -> Vec<SessionInfo> {
    let remotes = state.net.list_remotes();
    let mut list: Vec<SessionInfo> = state
        .net
        .list_discovered()
        .into_iter()
        .filter(|h| h.id != state.net.host_id && state.known.get(&h.id).is_none())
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

/// Hôtes auxquels on peut se reconnecter sans PIN.
#[tauri::command]
pub fn list_known(state: State<'_, AppState>) -> Vec<KnownInfo> {
    let discovered = state.net.list_discovered();
    let remotes = state.net.list_remotes();
    let mut list: Vec<KnownInfo> = state
        .known
        .list()
        .into_iter()
        .map(|k| {
            let found = discovered.iter().find(|d| d.id == k.host_id);
            let address = found
                .map(|d| d.address.clone())
                .unwrap_or_else(|| k.address.clone());
            let connected = remotes
                .iter()
                .find(|r| r.address == address || r.name == k.host_name);
            KnownInfo {
                online: found.is_some(),
                connected_id: connected.map(|r| r.id.clone()),
                address,
                host_id: k.host_id,
                host_name: k.host_name,
            }
        })
        .collect();
    list.sort_by(|a, b| a.host_name.to_lowercase().cmp(&b.host_name.to_lowercase()));
    list
}

/// Première connexion avec un PIN. Si l'hôte l'accepte, l'appareil est mémorisé.
#[tauri::command]
pub async fn join_session(
    state: State<'_, AppState>,
    address: String,
    pin: String,
) -> AppResult<RemoteSummary> {
    let pin: String = pin.chars().filter(|c| c.is_ascii_digit()).collect();
    if pin.len() != 6 {
        return Err(AppError::Remote("Le code PIN comporte 6 chiffres".into()));
    }
    if address.trim().is_empty() {
        return Err(AppError::Remote(
            "Choisissez une session ou saisissez son adresse (ex. 192.168.1.10:47474)".into(),
        ));
    }
    let address = with_port(&address);

    let Connected {
        session,
        host_id,
        grant,
    } = client::connect_with_pin(&address, &pin, &state.net.host_name).await?;

    if let Some(grant) = grant {
        state.known.upsert(KnownHost {
            host_id,
            host_name: session.name.clone(),
            device_id: grant.device_id,
            key: grant.key,
            address: address.clone(),
        });
    }

    let summary = session.summary();
    state.net.add_remote(Arc::new(session));
    Ok(summary)
}

/// Reconnexion à un hôte mémorisé, sans PIN.
#[tauri::command]
pub async fn connect_known(
    state: State<'_, AppState>,
    host_id: String,
    address: Option<String>,
) -> AppResult<RemoteSummary> {
    let host = state
        .known
        .get(&host_id)
        .ok_or_else(|| AppError::Remote("Appareil inconnu".into()))?;
    let address = match address {
        Some(a) if !a.trim().is_empty() => with_port(&a),
        _ => with_port(&host.address),
    };

    if let Some(existing) = state
        .net
        .list_remotes()
        .into_iter()
        .find(|r| r.address == address)
    {
        return Ok(existing);
    }

    let key = key_from_hex(&host.key)
        .ok_or_else(|| AppError::Remote("Clé mémorisée illisible : oubliez cet hôte".into()))?;
    let Connected { session, .. } =
        client::connect_with_key(&address, &host.device_id, &key, &state.net.host_name).await?;

    state.known.update_address(&host_id, &address);
    let summary = session.summary();
    state.net.add_remote(Arc::new(session));
    Ok(summary)
}

#[tauri::command]
pub fn forget_host(state: State<'_, AppState>, host_id: String) {
    state.known.remove(&host_id);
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
/// `remember` = l'appareil pourra se reconnecter sans PIN jusqu'à révocation.
#[tauri::command]
pub fn create_invitation(
    state: State<'_, AppState>,
    scope: String,
    write: bool,
    remember: bool,
    delete_mode: String,
) -> AppResult<InvitationInfo> {
    let scope = scope.trim_matches('/').to_string();
    let full = browser::resolve(&state.root, &scope)?;
    if !full.is_dir() {
        return Err(AppError::InvalidPath);
    }

    let inv = invitation::new_invitation(scope, write, remember, &delete_mode);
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

/// Appareils autorisés à se reconnecter à mon disque.
#[tauri::command]
pub fn list_trusted(state: State<'_, AppState>) -> Vec<TrustedInfo> {
    state.trust.list()
}

/// Révoque un appareil : il ne peut plus se reconnecter et perd l'accès en cours.
#[tauri::command]
pub fn revoke_device(state: State<'_, AppState>, device_id: String) -> bool {
    state.trust.remove(&device_id)
}

/// Modifie un appareil mémorisé : droit d'écriture, mode de suppression et dossier accessible.
#[tauri::command]
pub fn update_device(
    state: State<'_, AppState>,
    device_id: String,
    write: bool,
    delete_mode: String,
    scope: String,
) -> AppResult<()> {
    let scope = scope.trim_matches('/').to_string();
    let full = browser::resolve(&state.root, &scope)?;
    if !full.is_dir() {
        return Err(AppError::InvalidPath);
    }
    let mode = invitation::normalize_delete(&delete_mode);
    if state.trust.update(&device_id, write, &mode, &scope) {
        Ok(())
    } else {
        Err(AppError::Remote("Appareil inconnu".into()))
    }
}

/// Déconnecte un invité immédiatement (s'il est mémorisé, il pourra se reconnecter).
#[tauri::command]
pub fn kick_guest(state: State<'_, AppState>, guest_id: String) {
    state.control.kick(&guest_id);
}
