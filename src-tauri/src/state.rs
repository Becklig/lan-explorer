use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use uuid::Uuid;

use crate::locking::LockManager;
use crate::network::session::NetState;

/// Taille par défaut du cache des fichiers distants : 512 Mo.
const DEFAULT_CACHE_LIMIT: u64 = 512 * 1024 * 1024;

pub struct AppState {
    /// Racine du « Disque Hôte » : tout ce qui est exposé se trouve sous ce dossier.
    pub root: PathBuf,
    pub locks: Arc<LockManager>,
    pub net: Arc<NetState>,
    /// Limite du cache disque, en octets.
    pub cache_limit: AtomicU64,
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

impl AppState {
    pub fn new() -> Self {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let root = home.canonicalize().unwrap_or(home);
        Self {
            root,
            locks: Arc::new(LockManager::default()),
            net: Arc::new(NetState::new(Uuid::new_v4().to_string(), machine_name())),
            cache_limit: AtomicU64::new(DEFAULT_CACHE_LIMIT),
        }
    }
}
