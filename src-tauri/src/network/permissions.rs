use std::path::{Component, Path};

use crate::error::{AppError, AppResult};
use crate::fs::browser;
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

/// Convertit un chemin invité en chemin hôte et vérifie qu'il reste dans le périmètre autorisé
/// (les « .. » et les liens symboliques qui sortent du dossier sont refusés).
pub fn to_host_path(root: &Path, scope: &str, guest_path: &str) -> AppResult<String> {
    let joined = join_rel(scope, guest_path);
    let scope_abs = browser::resolve(root, scope)?;
    let full = browser::resolve(root, &joined)?;
    if !full.starts_with(&scope_abs) {
        return Err(AppError::InvalidPath);
    }

    // Un invité n'a jamais accès aux fichiers et dossiers cachés (clés SSH, profils de
    // navigateur, données de cette application…), même via un lien symbolique.
    if let Ok(rel) = full.strip_prefix(root) {
        let hidden = rel.components().any(|component| match component {
            Component::Normal(name) => name.to_string_lossy().starts_with('.'),
            _ => false,
        });
        if hidden {
            return Err(AppError::InvalidPath);
        }
    }

    // Ni aux données de l'application, même si elles ne sont pas dans un dossier caché.
    if let Ok(data) = std::fs::canonicalize(data_dir()) {
        if full.starts_with(&data) {
            return Err(AppError::InvalidPath);
        }
    }
    Ok(joined)
}
