use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::metadata::{kind_of, to_secs};
use super::places;
use crate::error::{AppError, AppResult};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    /// Chemin relatif au partage, ou « @disque/… ». Séparateur « / ».
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<u64>,
    pub kind: String,
    pub hidden: bool,
    pub locked_by: Option<String>,
}

/// Dossier de base d'un chemin (le partage, ou un disque) et reste du chemin.
pub fn base_of<'a>(root: &Path, rel: &'a str) -> AppResult<(PathBuf, &'a str)> {
    match places::split_volume(rel) {
        Some((id, tail)) => {
            let base =
                places::volume_base(id).ok_or_else(|| AppError::NotFound(rel.to_string()))?;
            Ok((base, tail))
        }
        None => Ok((root.to_path_buf(), rel)),
    }
}

/// Transforme un chemin de l'application en chemin réel, en garantissant qu'il reste sous sa base
/// (refuse « .. », les chemins absolus et les liens symboliques qui sortent).
pub fn resolve(root: &Path, rel: &str) -> AppResult<PathBuf> {
    let (base, tail) = base_of(root, rel)?;
    let mut full = base.clone();
    for component in Path::new(tail).components() {
        match component {
            Component::Normal(part) => full.push(part),
            Component::CurDir => {}
            _ => return Err(AppError::InvalidPath),
        }
    }
    let full = full
        .canonicalize()
        .map_err(|_| AppError::NotFound(rel.to_string()))?;
    if !full.starts_with(&base) {
        return Err(AppError::InvalidPath);
    }
    Ok(full)
}

pub fn list_dir(root: &Path, rel: &str) -> AppResult<Vec<FileEntry>> {
    let dir = resolve(root, rel)?;
    let mut out = Vec::new();

    for entry in std::fs::read_dir(&dir)? {
        let Ok(entry) = entry else { continue };
        let Ok(mut meta) = entry.metadata() else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let hidden = places::is_hidden(&name, &meta);
        if meta.file_type().is_symlink() {
            if let Ok(target) = std::fs::metadata(entry.path()) {
                meta = target;
            }
        }
        let is_dir = meta.is_dir();

        let joined = if rel.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", rel.trim_end_matches('/'), name)
        };
        // En passant par un disque, on retombe sur les chemins du partage quand on y entre.
        let path = if rel.starts_with('@') {
            match dir.join(&name).strip_prefix(root) {
                Ok(inside) => places::slash(inside),
                Err(_) => joined,
            }
        } else {
            joined
        };

        out.push(FileEntry {
            hidden,
            kind: kind_of(&name, is_dir),
            size: if is_dir { 0 } else { meta.len() },
            modified: meta.modified().ok().and_then(to_secs),
            locked_by: None,
            name,
            path,
            is_dir,
        });
    }

    // Dossiers d'abord, puis ordre alphabétique sans tenir compte de la casse.
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}
