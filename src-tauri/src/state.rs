use std::path::PathBuf;

use crate::locking::LockManager;

pub struct AppState {
    /// Racine du « Disque Hôte » : tout ce qui est exposé se trouve sous ce dossier.
    pub root: PathBuf,
    pub locks: LockManager,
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
            locks: LockManager::default(),
        }
    }
}
