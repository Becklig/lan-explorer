//! Création et suppression de fichiers et dossiers (utilisé par l'hôte et pour les invités).
use std::fs;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::browser;
use crate::backup::engine::utc_stamp;
use crate::error::{AppError, AppResult};
use crate::network::trust::now_secs;

/// Un nom créé par un invité : pas de séparateur, pas de point au début (fichiers cachés).
pub fn valid_new_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && name == name.trim()
        && name != "."
        && name != ".."
        && !name.starts_with('.')
        && !name.chars().any(|c| c == '/' || c == '\\' || c == '\0')
}

/// Prépare la création de `name` dans le dossier `parent_rel` (relatif à `root`, déjà validé).
/// Renvoie le chemin relatif et le chemin complet du futur élément.
pub fn new_child(
    root: &Path,
    parent_rel: &str,
    name: &str,
    must_not_exist: bool,
) -> AppResult<(String, PathBuf)> {
    if !valid_new_name(name) {
        return Err(AppError::Remote(
            "Nom invalide : pas de « / » et pas de point au début".into(),
        ));
    }
    let parent_full = browser::resolve(root, parent_rel)?;
    if !parent_full.is_dir() {
        return Err(AppError::InvalidPath);
    }
    let full = parent_full.join(name);
    if must_not_exist && full.symlink_metadata().is_ok() {
        return Err(AppError::Remote(format!("« {name} » existe déjà")));
    }
    let rel = if parent_rel.is_empty() {
        name.to_string()
    } else {
        format!("{}/{}", parent_rel.trim_end_matches('/'), name)
    };
    Ok((rel, full))
}

/// Dossier caché où sont déplacés les éléments supprimés (jamais visible par les invités).
pub fn trash_dir(root: &Path) -> PathBuf {
    root.join(".corbeille-lan-explorer")
}

/// « Supprime » en déplaçant dans la corbeille : rien n'est effacé définitivement.
pub fn move_to_trash(root: &Path, full: &Path, rel: &str, actor: &str) -> AppResult<()> {
    let id = Uuid::new_v4().simple().to_string();
    let target_dir = trash_dir(root).join(format!("{}_{}", utc_stamp(now_secs()), &id[..6]));
    fs::create_dir_all(&target_dir)?;
    let name = full.file_name().ok_or(AppError::InvalidPath)?;
    fs::rename(full, target_dir.join(name))?;
    let _ = fs::write(
        target_dir.join("origine.txt"),
        format!("Supprimé par : {actor}\nChemin d'origine : {rel}\n"),
    );
    Ok(())
}
