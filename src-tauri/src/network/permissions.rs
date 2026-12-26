use std::path::Path;

use crate::config::settings::Settings;
use crate::error::{AppError, AppResult};
use crate::fs::{browser, places};
use crate::state::data_dir;

/// Joint le dossier autorisé (« scope ») et un chemin donné par l'invité.
pub fn join_rel(scope: &str, path: &str) -> String {
    match (scope.is_empty(), path.is_empty()) {
        (true, _) => path.to_string(),
        (false, true) => scope.to_string(),
        (false, false) => format!("{}/{}", scope.trim_end_matches('/'), path),
    }
}

/// Retire le préfixe du périmètre : l'invité voit son dossier autorisé comme sa racine.
pub fn strip_scope(scope: &str, host_path: &str) -> String {
    if scope.is_empty() {
        return host_path.to_string();
    }
    host_path
        .strip_prefix(scope)
        .map(|s| s.trim_start_matches('/').to_string())
        .unwrap_or_else(|| host_path.to_string())
}

/// Vrai si le chemin traverse un élément caché sous `base`.
fn crosses_hidden(base: &Path, full: &Path) -> bool {
    let Ok(rel) = full.strip_prefix(base) else {
        return true;
    };
    let mut current = base.to_path_buf();
    for component in rel.components() {
        current.push(component);
        let name = component.as_os_str().to_string_lossy();
        match std::fs::symlink_metadata(&current) {
            Ok(meta) if !places::is_hidden(&name, &meta) => {}
            _ => return true,
        }
    }
    false
}

/// Convertit un chemin invité en chemin hôte et vérifie qu'il y a droit.
pub fn to_host_path(root: &Path, scope: &str, guest_path: &str) -> AppResult<String> {
    let joined = join_rel(scope, guest_path);

    // Sans dossier précis, un disque n'est accessible que si l'hôte l'a partagé.
    if scope.is_empty() {
        if let Some((id, _)) = places::split_volume(&joined) {
            let shared = Settings::load(&data_dir()).shared_drives;
            if !shared.iter().any(|d| d == id) {
                return Err(AppError::InvalidPath);
            }
        }
    }

    let full = browser::resolve(root, &joined)?;
    if !scope.is_empty() {
        let scope_abs = browser::resolve(root, scope)?;
        if !full.starts_with(&scope_abs) {
            return Err(AppError::InvalidPath);
        }
    }

    // Jamais de fichiers cachés (clés SSH, AppData, profils de navigateur…).
    let (base, _) = browser::base_of(root, &joined)?;
    if crosses_hidden(&base, &full) {
        return Err(AppError::InvalidPath);
    }

    // Ni les données de l'application, même si elles ne sont pas cachées.
    if let Ok(data) = std::fs::canonicalize(data_dir()) {
        if full.starts_with(&data) {
            return Err(AppError::InvalidPath);
        }
    }
    Ok(joined)
}
