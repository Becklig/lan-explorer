//! D'où viennent les fichiers à sauvegarder. Aujourd'hui : le disque d'un hôte (Parachute),
//! lu via la connexion chiffrée.
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tokio::runtime::Handle;

use crate::error::{AppError, AppResult};
use crate::fs::transfer::MAX_CHUNK;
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

fn unexpected() -> AppError {
    AppError::Remote("Réponse inattendue de l'hôte".into())
}

pub struct RemoteSource {
    handle: Handle,
    session: Arc<RemoteSession>,
    base: String,
}

impl RemoteSource {
    /// À utiliser depuis un thread bloquant (`spawn_blocking`) : les appels réseau
    /// asynchrones sont exécutés via `handle`.
    pub fn new(handle: Handle, session: Arc<RemoteSession>, base: String) -> Self {
        Self {
            handle,
            session,
            base,
        }
    }

    fn call(&self, req: Request) -> AppResult<Response> {
        let reply = self
            .handle
            .block_on(self.session.request(&req))
            .map_err(|_| AppError::Remote("Connexion perdue avec l'hôte".into()))?;
        match reply {
            Response::Error { message } => Err(AppError::Remote(message)),
            other => Ok(other),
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
