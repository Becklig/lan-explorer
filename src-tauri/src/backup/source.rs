//! D'où viennent les fichiers à sauvegarder :
//! - le disque d'un hôte, lu via la connexion chiffrée (Parachute) ;
//! - un dossier de ce PC (Coffre-fort).
use std::fs::{self, File};
use std::io::{Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tokio::runtime::Handle;

use crate::error::{AppError, AppResult};
use crate::fs::metadata::to_secs;
use crate::fs::transfer::{read_full, MAX_CHUNK};
use crate::network::permissions::join_rel;
use crate::network::protocol::{Request, Response};
use crate::network::session::RemoteSession;

pub struct ScanItem {
    /// Chemin relatif au dossier sauvegardé.
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<u64>,
}

pub trait Source: Send + Sync {
    fn scan(&self) -> AppResult<Vec<ScanItem>>;
    /// Lit des octets à partir de `offset` ; renvoie 0 à la fin du fichier.
    fn read_at(&self, path: &str, offset: u64, buf: &mut [u8]) -> AppResult<usize>;
}

/// Envoie une requête depuis un thread bloquant (`spawn_blocking`). `None` = connexion perdue.
pub fn blocking_request(handle: &Handle, session: &RemoteSession, req: Request) -> Option<Response> {
    handle.block_on(session.request(&req)).ok()
}

fn unexpected() -> AppError {
    AppError::Remote("Réponse inattendue de l'hôte".into())
}

// ----------------------------------------------------------------- Parachute

pub struct RemoteSource {
    handle: Handle,
    session: Arc<RemoteSession>,
    base: String,
}

impl RemoteSource {
    pub fn new(handle: Handle, session: Arc<RemoteSession>, base: String) -> Self {
        Self {
            handle,
            session,
            base,
        }
    }

    /// Les erreurs de lecture côté hôte sont des erreurs « Remote » : le moteur saute alors le
    /// fichier concerné, sauf si la connexion est perdue.
    fn call(&self, req: Request) -> AppResult<Response> {
        match blocking_request(&self.handle, &self.session, req) {
            None => Err(AppError::Remote("Connexion perdue avec l'hôte".into())),
            Some(Response::Error { message }) => Err(AppError::Remote(message)),
            Some(other) => Ok(other),
        }
    }

    fn full(&self, rel: &str) -> String {
        join_rel(&self.base, rel)
    }
}

impl Source for RemoteSource {
    fn scan(&self) -> AppResult<Vec<ScanItem>> {
        let mut out = Vec::new();
        let mut stack = vec![String::new()];
        while let Some(dir) = stack.pop() {
            let reply = self.call(Request::ListDir {
                path: self.full(&dir),
            })?;
            let Response::Entries { entries } = reply else {
                return Err(unexpected());
            };
            for entry in entries {
                let rel = if dir.is_empty() {
                    entry.name.clone()
                } else {
                    format!("{dir}/{}", entry.name)
                };
                if entry.is_dir {
                    out.push(ScanItem {
                        path: rel.clone(),
                        is_dir: true,
                        size: 0,
                        modified: entry.modified,
                    });
                    stack.push(rel);
                } else {
                    out.push(ScanItem {
                        path: rel,
                        is_dir: false,
                        size: entry.size,
                        modified: entry.modified,
                    });
                }
            }
        }
        Ok(out)
    }

    fn read_at(&self, path: &str, offset: u64, buf: &mut [u8]) -> AppResult<usize> {
        let full = self.full(path);
        let mut filled = 0usize;
        while filled < buf.len() {
            let want = (buf.len() - filled).min(MAX_CHUNK);
            let reply = self.call(Request::ReadChunk {
                path: full.clone(),
                offset: offset + filled as u64,
                len: want as u32,
            })?;
            let Response::Chunk { data, eof, .. } = reply else {
                return Err(unexpected());
            };
            let bytes = B64
                .decode(data)
                .map_err(|_| AppError::Net("données invalides".into()))?;
            if bytes.is_empty() {
                break;
            }
            if bytes.len() > want {
                return Err(AppError::Net("bloc plus gros que demandé".into()));
            }
            buf[filled..filled + bytes.len()].copy_from_slice(&bytes);
            filled += bytes.len();
            if eof {
                break;
            }
        }
        Ok(filled)
    }
}

// -------------------------------------------------------------- Coffre-fort

pub struct LocalSource {
    root: PathBuf,
    exclude: Vec<PathBuf>,
}

impl LocalSource {
    /// `exclude` : dossiers à ne jamais sauvegarder (données de l'application, restaurations, cache).
    pub fn new(root: PathBuf, exclude: Vec<PathBuf>) -> Self {
        let exclude = exclude
            .into_iter()
            .map(|p| fs::canonicalize(&p).unwrap_or(p))
            .collect();
        Self { root, exclude }
    }

    fn full(&self, rel: &str) -> AppResult<PathBuf> {
        let mut out = self.root.clone();
        for component in Path::new(rel).components() {
            match component {
                Component::Normal(part) => out.push(part),
                _ => return Err(AppError::InvalidPath),
            }
        }
        Ok(out)
    }
}

impl Source for LocalSource {
    fn scan(&self) -> AppResult<Vec<ScanItem>> {
        let mut out = Vec::new();
        let mut stack = vec![String::new()];
        while let Some(dir) = stack.pop() {
            let abs = if dir.is_empty() {
                self.root.clone()
            } else {
                self.root.join(&dir)
            };
            // Dossier illisible : ignoré.
            let Ok(entries) = fs::read_dir(&abs) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(".lanexp-upload") || name.ends_with(".part") {
                    continue;
                }
                if self.exclude.iter().any(|ex| abs.join(&name).starts_with(ex)) {
                    continue;
                }
                let Ok(file_type) = entry.file_type() else {
                    continue;
                };
                // Les liens symboliques ne sont pas suivis.
                if file_type.is_symlink() {
                    continue;
                }
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                let rel = if dir.is_empty() {
                    name.clone()
                } else {
                    format!("{dir}/{name}")
                };
                let modified = meta.modified().ok().and_then(to_secs);
                if file_type.is_dir() {
                    out.push(ScanItem {
                        path: rel.clone(),
                        is_dir: true,
                        size: 0,
                        modified,
                    });
                    stack.push(rel);
                } else if file_type.is_file() {
                    out.push(ScanItem {
                        path: rel,
                        is_dir: false,
                        size: meta.len(),
                        modified,
                    });
                }
            }
        }
        Ok(out)
    }

    fn read_at(&self, path: &str, offset: u64, buf: &mut [u8]) -> AppResult<usize> {
        let full = self.full(path)?;
        // Erreur « Remote » : le moteur saute le fichier illisible et continue.
        let unreadable = |e: std::io::Error| AppError::Remote(format!("Lecture impossible : {e}"));
        let mut file = File::open(&full).map_err(unreadable)?;
        file.seek(SeekFrom::Start(offset)).map_err(unreadable)?;
        read_full(&mut file, buf).map_err(unreadable)
    }
}
