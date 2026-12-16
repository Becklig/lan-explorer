use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use uuid::Uuid;

use crate::backup::jobs::JobStore;
use crate::locking::LockManager;
use crate::network::session::NetState;
use crate::network::trust::{KnownHosts, TrustStore};

/// Taille par défaut du cache des fichiers distants : 512 Mo.
const DEFAULT_CACHE_LIMIT: u64 = 512 * 1024 * 1024;

pub struct AppState {
    /// Racine du « Disque Hôte » : tout ce qui est exposé se trouve sous ce dossier.
    pub root: PathBuf,
    pub locks: Arc<LockManager>,
    pub net: Arc<NetState>,
    /// Limite du cache disque, en octets.
    pub cache_limit: AtomicU64,
    /// Appareils autorisés à se reconnecter à mon disque.
    pub trust: Arc<TrustStore>,
    /// Hôtes auxquels je peux me reconnecter sans PIN.
    pub known: Arc<KnownHosts>,
    /// Backups configurés sur ce PC.
    pub jobs: Arc<JobStore>,
}

pub fn machine_name() -> String {
    std::env::var("COMPUTERNAME")
        .ok()
        .or_else(|| {
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|s| s.trim().to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Mon PC".to_string())
}

/// Dossier de données persistantes (identité, appareils mémorisés, backups).
pub fn data_dir() -> PathBuf {
    // Permet de lancer une seconde instance de test avec sa propre identité.
    if let Some(custom) = std::env::var_os("LAN_EXPLORER_DATA") {
        return PathBuf::from(custom);
    }
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.unwrap_or_else(|| PathBuf::from(".")).join("lan-explorer")
}

/// Identité permanente de cet hôte (nécessaire pour être reconnu par les appareils mémorisés).
fn load_host_id(dir: &Path) -> String {
    let path = dir.join("identity.json");
    let saved = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.get("hostId").and_then(|v| v.as_str()).map(String::from));
    if let Some(id) = saved {
        return id;
    }
    let id = Uuid::new_v4().to_string();
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(&path, format!("{{\"hostId\":\"{id}\"}}"));
    id
}

impl AppState {
    pub fn new() -> Self {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let root = home.canonicalize().unwrap_or(home);

        let dir = data_dir();
        let host_id = load_host_id(&dir);

        Self {
            root,
            locks: Arc::new(LockManager::default()),
            net: Arc::new(NetState::new(host_id, machine_name())),
            cache_limit: AtomicU64::new(DEFAULT_CACHE_LIMIT),
            trust: Arc::new(TrustStore::load(dir.join("trusted-devices.json"))),
            known: Arc::new(KnownHosts::load(dir.join("known-hosts.json"))),
            jobs: Arc::new(JobStore::load(dir.join("backup-jobs.json"))),
        }
    }
}
