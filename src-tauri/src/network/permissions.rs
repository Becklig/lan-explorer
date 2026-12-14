use std::path::Path;

use crate::error::{AppError, AppResult};
use crate::fs::browser;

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
    Ok(joined)
}
