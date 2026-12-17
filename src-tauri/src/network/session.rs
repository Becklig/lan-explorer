use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mdns_sd::ServiceDaemon;
use serde::Serialize;
use tokio::sync::Mutex as AsyncMutex;
use uuid::Uuid;

use super::protocol::{Request, Response};
use super::transport::SecureChannel;
use crate::error::{AppError, AppResult};

#[derive(Clone)]
pub struct Invitation {
    pub pin: String,
    pub scope: String,
    pub write: bool,
    pub remember: bool,
    pub vault: bool,
    pub quota: u64,
    pub expires: Instant,
    pub attempts_left: u8,
}

/// Invité connecté à MON disque.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestInfo {
    pub id: String,
    pub name: String,
    pub scope: String,
    pub write: bool,
    pub address: String,
    pub device_id: Option<String>,
    pub vault: bool,
    pub quota: u64,
}

#[derive(Clone)]
pub struct DiscoveredHost {
    pub id: String,
    pub name: String,
    pub address: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSummary {
    pub id: String,
    pub name: String,
    pub address: String,
    pub write: bool,
}

/// Connexion de MON application vers le disque d'un hôte.
pub struct RemoteSession {
    pub id: String,
    pub host_id: String,
    pub name: String,
    pub address: String,
    pub write: bool,
    chan: AsyncMutex<SecureChannel>,
}

impl RemoteSession {
    pub fn new(
        host_id: String,
        name: String,
        address: String,
        write: bool,
        chan: SecureChannel,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            host_id,
            name,
            address,
            write,
            chan: AsyncMutex::new(chan),
        }
    }

    pub fn summary(&self) -> RemoteSummary {
        RemoteSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            address: self.address.clone(),
            write: self.write,
        }
    }

    pub async fn request(&self, req: &Request) -> AppResult<Response> {
        let mut chan = self.chan.lock().await;
        let exchange = async {
            chan.send(req).await?;
            chan.recv::<Response>().await
        };
        // Un hôte qui ne répond plus ne doit pas bloquer l'application indéfiniment.
        match tokio::time::timeout(Duration::from_secs(45), exchange).await {
            Ok(result) => result,
            Err(_) => Err(AppError::Net("L'hôte ne répond plus".into())),
        }
    }

    pub async fn close(&self) {
        let mut chan = self.chan.lock().await;
        let _ = chan.send(&Request::Bye).await;
    }
}

pub struct NetState {
    pub host_id: String,
    pub host_name: String,
    port: AtomicU16,
    invitation: Mutex<Option<Invitation>>,
    guests: Mutex<HashMap<String, GuestInfo>>,
    discovered: Mutex<HashMap<String, DiscoveredHost>>,
    remotes: Mutex<HashMap<String, Arc<RemoteSession>>>,
    mdns: Mutex<Option<ServiceDaemon>>,
}

impl NetState {
    pub fn new(host_id: String, host_name: String) -> Self {
        Self {
            host_id,
            host_name,
            port: AtomicU16::new(0),
            invitation: Mutex::new(None),
            guests: Mutex::new(HashMap::new()),
            discovered: Mutex::new(HashMap::new()),
            remotes: Mutex::new(HashMap::new()),
            mdns: Mutex::new(None),
        }
    }

    pub fn port(&self) -> u16 {
        self.port.load(Ordering::Relaxed)
    }
    pub fn set_port(&self, port: u16) {
        self.port.store(port, Ordering::Relaxed);
    }
    pub fn set_mdns(&self, daemon: ServiceDaemon) {
        *self.mdns.lock().unwrap() = Some(daemon);
    }

    // --- Invitation (une seule à la fois) ---
    pub fn set_invitation(&self, invitation: Invitation) {
        *self.invitation.lock().unwrap() = Some(invitation);
    }
    pub fn clear_invitation(&self) {
        *self.invitation.lock().unwrap() = None;
    }
    /// Consomme un essai de connexion. L'invitation disparaît quand elle expire ou
    /// quand ses essais sont épuisés.
    pub fn begin_attempt(&self) -> Option<Invitation> {
        let mut guard = self.invitation.lock().unwrap();
        let expired = guard.as_ref().map(|i| Instant::now() > i.expires)?;
        if expired {
            *guard = None;
            return None;
        }
        let inv = guard.as_mut()?;
        inv.attempts_left = inv.attempts_left.saturating_sub(1);
        let snapshot = inv.clone();
        if snapshot.attempts_left == 0 {
            *guard = None;
        }
        Some(snapshot)
    }

    // --- Invités connectés à mon disque ---
    pub fn add_guest(&self, guest: GuestInfo) {
        self.guests.lock().unwrap().insert(guest.id.clone(), guest);
    }
    pub fn remove_guest(&self, id: &str) {
        self.guests.lock().unwrap().remove(id);
    }
    pub fn list_guests(&self) -> Vec<GuestInfo> {
        self.guests.lock().unwrap().values().cloned().collect()
    }

    // --- Hôtes découverts par mDNS ---
    pub fn set_discovered(&self, key: String, host: DiscoveredHost) {
        self.discovered.lock().unwrap().insert(key, host);
    }
    pub fn remove_discovered(&self, key: &str) {
        self.discovered.lock().unwrap().remove(key);
    }
    pub fn list_discovered(&self) -> Vec<DiscoveredHost> {
        self.discovered.lock().unwrap().values().cloned().collect()
    }

    // --- Mes connexions vers des hôtes ---
    pub fn add_remote(&self, session: Arc<RemoteSession>) {
        self.remotes.lock().unwrap().insert(session.id.clone(), session);
    }
    pub fn get_remote(&self, id: &str) -> Option<Arc<RemoteSession>> {
        self.remotes.lock().unwrap().get(id).cloned()
    }
    pub fn find_remote_by_host(&self, host_id: &str) -> Option<Arc<RemoteSession>> {
        self.remotes
            .lock()
            .unwrap()
            .values()
            .find(|s| s.host_id == host_id)
            .cloned()
    }
    pub fn remove_remote(&self, id: &str) -> Option<Arc<RemoteSession>> {
        self.remotes.lock().unwrap().remove(id)
    }
    pub fn list_remotes(&self) -> Vec<RemoteSummary> {
        self.remotes
            .lock()
            .unwrap()
            .values()
            .map(|s| s.summary())
            .collect()
    }
}
