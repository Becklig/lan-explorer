//! Côté hôte : emplacement des coffres-forts des invités.
//! Disposition : <données>/vaults/<identifiant de l'appareil>/<identifiant du backup>/...
//! L'hôte ne stocke que des blocs chiffrés ; il n'a jamais la clé.
use std::fs;
use std::path::{Path, PathBuf};

use super::store::LocalBlobStore;
use crate::error::{AppError, AppResult};
use crate::state::data_dir;

/// Identifiant au format UUID (hexadécimal et tirets) : interdit toute traversée de dossier.
pub fn valid_id(text: &str) -> bool {
    text.len() == 36 && text.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

pub fn vault_root(device_id: &str) -> AppResult<PathBuf> {
    if !valid_id(device_id) {
        return Err(AppError::InvalidPath);
    }
    Ok(data_dir().join("vaults").join(device_id))
}

pub fn repo_dir(device_id: &str, repo: &str) -> AppResult<PathBuf> {
    if !valid_id(repo) {
        return Err(AppError::InvalidPath);
    }
    Ok(vault_root(device_id)?.join(repo))
}

pub fn repo_store(device_id: &str, repo: &str) -> AppResult<LocalBlobStore> {
    Ok(LocalBlobStore::new(repo_dir(device_id, repo)?))
}

/// Taille totale d'un dossier, en octets.
pub fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(meta) if meta.is_dir() => dir_size(&entry.path()),
            Ok(meta) => meta.len(),
            Err(_) => 0,
        })
        .sum()
}
