//! Couche de stockage de blobs déjà chiffrés. Aujourd'hui : un dossier local (Parachute).
//! Le Coffre-fort ajoutera une implémentation qui stocke chez l'hôte.
use std::fs;
use std::path::PathBuf;

use crate::error::{AppError, AppResult};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Chunk,
    Snapshot,
}

pub trait BlobStore: Send + Sync {
    fn has(&self, kind: Kind, name: &str) -> AppResult<bool>;
    fn put(&self, kind: Kind, name: &str, data: &[u8]) -> AppResult<()>;
    fn get(&self, kind: Kind, name: &str) -> AppResult<Vec<u8>>;
    fn list(&self, kind: Kind) -> AppResult<Vec<String>>;
    fn delete(&self, kind: Kind, name: &str) -> AppResult<()>;
}

/// Un nom valide est une chaîne hexadécimale en minuscules (64 caractères pour un bloc,
/// 32 pour un snapshot) : cela interdit toute traversée de dossier.
pub fn valid_name(kind: Kind, name: &str) -> bool {
    let len = match kind {
        Kind::Chunk => 64,
        Kind::Snapshot => 32,
    };
    name.len() == len
        && name
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub struct LocalBlobStore {
    dir: PathBuf,
}

impl LocalBlobStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Taille stockée d'un blob (pour le calcul du quota).
    pub fn size(&self, kind: Kind, name: &str) -> Option<u64> {
        let path = self.path(kind, name).ok()?;
        fs::metadata(path).ok().map(|m| m.len())
    }

    fn path(&self, kind: Kind, name: &str) -> AppResult<PathBuf> {
        if !valid_name(kind, name) {
            return Err(AppError::InvalidPath);
        }
        Ok(match kind {
            Kind::Chunk => self.dir.join("chunks").join(&name[..2]).join(name),
            Kind::Snapshot => self.dir.join("snapshots").join(format!("{name}.snap")),
        })
    }
}

impl BlobStore for LocalBlobStore {
    fn has(&self, kind: Kind, name: &str) -> AppResult<bool> {
        Ok(self.path(kind, name)?.is_file())
    }

    fn put(&self, kind: Kind, name: &str, data: &[u8]) -> AppResult<()> {
        let path = self.path(kind, name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, data)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    fn get(&self, kind: Kind, name: &str) -> AppResult<Vec<u8>> {
        Ok(fs::read(self.path(kind, name)?)?)
    }

    fn list(&self, kind: Kind) -> AppResult<Vec<String>> {
        let mut out = Vec::new();
        match kind {
            Kind::Chunk => {
                if let Ok(subdirs) = fs::read_dir(self.dir.join("chunks")) {
                    for sub in subdirs.flatten() {
                        if let Ok(files) = fs::read_dir(sub.path()) {
                            for file in files.flatten() {
                                let name = file.file_name().to_string_lossy().into_owned();
                                if valid_name(Kind::Chunk, &name) {
                                    out.push(name);
                                }
                            }
                        }
                    }
                }
            }
            Kind::Snapshot => {
                if let Ok(files) = fs::read_dir(self.dir.join("snapshots")) {
                    for file in files.flatten() {
                        let name = file.file_name().to_string_lossy().into_owned();
                        if let Some(id) = name.strip_suffix(".snap") {
                            if valid_name(Kind::Snapshot, id) {
                                out.push(id.to_string());
                            }
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    fn delete(&self, kind: Kind, name: &str) -> AppResult<()> {
        match fs::remove_file(self.path(kind, name)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
