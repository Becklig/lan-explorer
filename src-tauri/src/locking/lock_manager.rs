use std::collections::HashMap;
use std::sync::Mutex;

use crate::error::{AppError, AppResult};

/// Verrous en mémoire : chemin relatif -> participant qui édite le fichier.
#[derive(Default)]
pub struct LockManager {
    locks: Mutex<HashMap<String, String>>,
}

impl LockManager {
    pub fn lock(&self, path: &str, owner: &str) -> AppResult<()> {
        let mut guard = self.locks.lock().unwrap();
        if let Some(current) = guard.get(path) {
            if current != owner {
                return Err(AppError::Locked(current.clone()));
            }
        }
        guard.insert(path.to_string(), owner.to_string());
        Ok(())
    }

    pub fn unlock(&self, path: &str, owner: &str) -> AppResult<()> {
        let mut guard = self.locks.lock().unwrap();
        if let Some(current) = guard.get(path) {
            if current != owner {
                return Err(AppError::Locked(current.clone()));
            }
        }
        guard.remove(path);
        Ok(())
    }

    pub fn owner(&self, path: &str) -> Option<String> {
        self.locks.lock().unwrap().get(path).cloned()
    }

    /// Verrou posé par un autre participant sur ce chemin ou sous ce dossier.
    pub fn locked_by_other(&self, prefix: &str, me: &str) -> Option<String> {
        let sub = format!("{prefix}/");
        self.locks
            .lock()
            .unwrap()
            .iter()
            .find(|(path, owner)| {
                (path.as_str() == prefix || path.starts_with(&sub)) && owner.as_str() != me
            })
            .map(|(_, owner)| owner.clone())
    }

    /// Supprime les verrous sur ce chemin et sous ce dossier (élément supprimé).
    pub fn remove_under(&self, prefix: &str) {
        let sub = format!("{prefix}/");
        self.locks
            .lock()
            .unwrap()
            .retain(|path, _| path.as_str() != prefix && !path.starts_with(&sub));
    }

    /// Libère tous les verrous d'un participant (déconnexion).
    pub fn release_all(&self, owner: &str) {
        self.locks.lock().unwrap().retain(|_, o| o.as_str() != owner);
    }
}
