use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::metadata::{kind_of, to_secs};
use crate::error::{AppError, AppResult};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    /// Chemin relatif à la racine partagée, séparateur « / ».
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<u64>,
    pub kind: String,
    pub hidden: bool,
    pub locked_by: Option<String>,
}

/// Transforme un chemin relatif en chemin réel en garantissant qu'il reste sous `root`
/// (refuse « .. », les chemins absolus et les liens symboliques qui sortent du partage).
/// `root` doit déjà être canonique.
pub fn resolve(root: &Path, rel: &str) -> AppResult<PathBuf> {
    let rel_path = Path::new(rel);
    for component in rel_path.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => return Err(AppError::InvalidPath),
        }
    }
    let full = root
        .join(rel_path)
        .canonicalize()
        .map_err(|_| AppError::NotFound(rel.to_string()))?;
    if !full.starts_with(root) {
        return Err(AppError::InvalidPath);
    }
    Ok(full)
}

pub fn list_dir(root: &Path, rel: &str) -> AppResult<Vec<FileEntry>> {
    let dir = resolve(root, rel)?;
    let mut out = Vec::new();

    for entry in std::fs::read_dir(&dir)? {
        let Ok(entry) = entry else { continue };
        let Ok(meta) = entry.metadata() else { continue };

        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = meta.is_dir();
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", rel.trim_end_matches('/'), name)
        };

        out.push(FileEntry {
            hidden: name.starts_with('.'),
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
