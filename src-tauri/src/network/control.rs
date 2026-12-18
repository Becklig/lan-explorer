//! Contrôle de l'hôte sur les invités : demandes de suppression à approuver, déconnexions.
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;
use uuid::Uuid;

use super::trust::now_secs;

/// Sans réponse de l'hôte, la demande est refusée. Doit rester inférieur au délai d'attente
/// d'une requête côté invité (45 s).
const APPROVAL_TIMEOUT: Duration = Duration::from_secs(40);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingDelete {
    pub id: String,
    pub guest: String,
    pub path: String,
    pub is_dir: bool,
    pub created: u64,
}

#[derive(Default)]
pub struct HostControl {
    pending: Mutex<HashMap<String, PendingDelete>>,
    senders: Mutex<HashMap<String, oneshot::Sender<bool>>>,
    kicked: Mutex<HashSet<String>>,
}

impl HostControl {
    /// Demande à l'hôte d'autoriser une suppression et attend sa réponse.
    pub async fn request_delete(&self, app: &AppHandle, guest: &str, path: &str, is_dir: bool) -> bool {
        let id = Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        let pending = PendingDelete {
            id: id.clone(),
            guest: guest.to_string(),
            path: path.to_string(),
            is_dir,
            created: now_secs(),
        };
        self.pending.lock().unwrap().insert(id.clone(), pending.clone());
        self.senders.lock().unwrap().insert(id.clone(), tx);
        let _ = app.emit("delete-request", pending);

        let decision = tokio::time::timeout(APPROVAL_TIMEOUT, rx).await;

        self.pending.lock().unwrap().remove(&id);
        self.senders.lock().unwrap().remove(&id);
        let _ = app.emit("delete-request-done", id);
        matches!(decision, Ok(Ok(true)))
    }

    /// Réponse de l'hôte à une demande. Faux si la demande a déjà expiré.
    pub fn answer(&self, id: &str, allow: bool) -> bool {
        let sender = self.senders.lock().unwrap().remove(id);
        match sender {
            Some(tx) => tx.send(allow).is_ok(),
            None => false,
        }
    }

    pub fn list_pending(&self) -> Vec<PendingDelete> {
        let mut list: Vec<PendingDelete> = self.pending.lock().unwrap().values().cloned().collect();
        list.sort_by_key(|p| p.created);
        list
    }

    pub fn kick(&self, guest_id: &str) {
        self.kicked.lock().unwrap().insert(guest_id.to_string());
    }

    pub fn is_kicked(&self, guest_id: &str) -> bool {
        self.kicked.lock().unwrap().contains(guest_id)
    }

    pub fn forget(&self, guest_id: &str) {
        self.kicked.lock().unwrap().remove(guest_id);
    }
}
