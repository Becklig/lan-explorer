//! Appareils mémorisés : côté hôte (appareils autorisés) et côté invité (hôtes connus).
//! Les clés sont stockées en hexadécimal dans des fichiers JSON à accès restreint.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn key_from_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

pub fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub fn load_list<T: DeserializeOwned>(path: &Path) -> Vec<T> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_list<T: Serialize>(path: &Path, list: &[T]) {
    if let Ok(json) = serde_json::to_vec_pretty(list) {
        let _ = write_private(path, &json);
    }
}

// ---------------------------------------------------------------- côté hôte

fn default_delete() -> String {
    "ask".to_string()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustedDevice {
    pub device_id: String,
    pub name: String,
    /// Clé secrète partagée (hexadécimal).
    pub key: String,
    /// Dossier accessible (vide = tout le disque partagé).
    pub scope: String,
    pub write: bool,
    /// Suppression : « deny », « ask » (avec confirmation de l'hôte) ou « allow ».
    #[serde(default = "default_delete")]
    pub delete: String,
    pub created: u64,
    pub last_seen: u64,
}

/// Vue sans la clé, envoyée à l'interface.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustedInfo {
    pub device_id: String,
    pub name: String,
    pub scope: String,
    pub write: bool,
    pub delete: String,
    pub created: u64,
    pub last_seen: u64,
}

pub struct TrustStore {
    path: PathBuf,
    devices: Mutex<Vec<TrustedDevice>>,
}

impl TrustStore {
    pub fn load(path: PathBuf) -> Self {
        let devices = load_list(&path);
        Self {
            path,
            devices: Mutex::new(devices),
        }
    }

    pub fn add(&self, device: TrustedDevice) {
        let mut guard = self.devices.lock().unwrap();
        guard.push(device);
        save_list(&self.path, &guard);
    }

    pub fn get(&self, device_id: &str) -> Option<TrustedDevice> {
        self.devices
            .lock()
            .unwrap()
            .iter()
            .find(|d| d.device_id == device_id)
            .cloned()
    }

    pub fn touch(&self, device_id: &str) {
        let mut guard = self.devices.lock().unwrap();
        if let Some(device) = guard.iter_mut().find(|d| d.device_id == device_id) {
            device.last_seen = now_secs();
        }
        save_list(&self.path, &guard);
    }

    pub fn remove(&self, device_id: &str) -> bool {
        let mut guard = self.devices.lock().unwrap();
        let before = guard.len();
        guard.retain(|d| d.device_id != device_id);
        let removed = guard.len() != before;
        if removed {
            save_list(&self.path, &guard);
        }
        removed
    }

    /// Modifie les droits d'un appareil (effet immédiat sur ses sessions ouvertes).
    pub fn update(&self, device_id: &str, write: bool, delete: &str, scope: &str) -> bool {
        let mut guard = self.devices.lock().unwrap();
        let Some(device) = guard.iter_mut().find(|d| d.device_id == device_id) else {
            return false;
        };
        device.write = write;
        device.delete = delete.to_string();
        device.scope = scope.to_string();
        save_list(&self.path, &guard);
        true
    }

    pub fn list(&self) -> Vec<TrustedInfo> {
        self.devices
            .lock()
            .unwrap()
            .iter()
            .map(|d| TrustedInfo {
                device_id: d.device_id.clone(),
                name: d.name.clone(),
                scope: d.scope.clone(),
                write: d.write,
                delete: d.delete.clone(),
                created: d.created,
                last_seen: d.last_seen,
            })
            .collect()
    }
}

// -------------------------------------------------------------- côté invité

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownHost {
    pub host_id: String,
    pub host_name: String,
    pub device_id: String,
    /// Clé secrète partagée (hexadécimal).
    pub key: String,
    /// Dernière adresse connue (ip:port).
    pub address: String,
}

pub struct KnownHosts {
    path: PathBuf,
    hosts: Mutex<Vec<KnownHost>>,
}

impl KnownHosts {
    pub fn load(path: PathBuf) -> Self {
        let hosts = load_list(&path);
        Self {
            path,
            hosts: Mutex::new(hosts),
        }
    }

    pub fn upsert(&self, host: KnownHost) {
        let mut guard = self.hosts.lock().unwrap();
        guard.retain(|h| h.host_id != host.host_id);
        guard.push(host);
        save_list(&self.path, &guard);
    }

    pub fn get(&self, host_id: &str) -> Option<KnownHost> {
        self.hosts
            .lock()
            .unwrap()
            .iter()
            .find(|h| h.host_id == host_id)
            .cloned()
    }

    pub fn update_address(&self, host_id: &str, address: &str) {
        let mut guard = self.hosts.lock().unwrap();
        if let Some(host) = guard.iter_mut().find(|h| h.host_id == host_id) {
            host.address = address.to_string();
        }
        save_list(&self.path, &guard);
    }

    pub fn remove(&self, host_id: &str) {
        let mut guard = self.hosts.lock().unwrap();
        guard.retain(|h| h.host_id != host_id);
        save_list(&self.path, &guard);
    }

    pub fn list(&self) -> Vec<KnownHost> {
        self.hosts.lock().unwrap().clone()
    }
}
