//! Stockage des blobs chiffrés chez un hôte (Coffre-fort). L'hôte ne voit que du chiffré.
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use tokio::runtime::Handle;

use super::source::blocking_request;
use super::store::{BlobStore, Kind};
use crate::error::{AppError, AppResult};
use crate::network::protocol::{Request, Response};
use crate::network::session::RemoteSession;

pub struct RemoteBlobStore {
    handle: Handle,
    session: Arc<RemoteSession>,
    repo: String,
}

fn kind_name(kind: Kind) -> String {
    match kind {
        Kind::Chunk => "chunk".to_string(),
        Kind::Snapshot => "snapshot".to_string(),
    }
}

fn unexpected() -> AppError {
    AppError::Net("réponse inattendue de l'hôte".into())
}

impl RemoteBlobStore {
    /// À utiliser depuis un thread bloquant (`spawn_blocking`).
    pub fn new(handle: Handle, session: Arc<RemoteSession>, repo: String) -> Self {
        Self {
            handle,
            session,
            repo,
        }
    }

    /// Les erreurs du stockage sont des erreurs « Net » : le moteur arrête alors la sauvegarde
    /// au lieu de sauter silencieusement des fichiers.
    fn call(&self, req: Request) -> AppResult<Response> {
        match blocking_request(&self.handle, &self.session, req) {
            None => Err(AppError::Net("Connexion perdue avec l'hôte".into())),
            Some(Response::Error { message }) => Err(AppError::Net(message)),
            Some(other) => Ok(other),
        }
    }
}

impl BlobStore for RemoteBlobStore {
    fn has(&self, kind: Kind, name: &str) -> AppResult<bool> {
        let reply = self.call(Request::VaultHas {
            repo: self.repo.clone(),
            kind: kind_name(kind),
            name: name.to_string(),
        })?;
        match reply {
            Response::Flag { value } => Ok(value),
            _ => Err(unexpected()),
        }
    }

    fn put(&self, kind: Kind, name: &str, data: &[u8]) -> AppResult<()> {
        let reply = self.call(Request::VaultPut {
            repo: self.repo.clone(),
            kind: kind_name(kind),
            name: name.to_string(),
            data: B64.encode(data),
        })?;
        match reply {
            Response::Done => Ok(()),
            _ => Err(unexpected()),
        }
    }

    fn get(&self, kind: Kind, name: &str) -> AppResult<Vec<u8>> {
        let reply = self.call(Request::VaultGet {
            repo: self.repo.clone(),
            kind: kind_name(kind),
            name: name.to_string(),
        })?;
        match reply {
            Response::Blob { data } => B64
                .decode(data)
                .map_err(|_| AppError::Net("données invalides".into())),
            _ => Err(unexpected()),
        }
    }

    fn list(&self, kind: Kind) -> AppResult<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let reply = self.call(Request::VaultList {
                repo: self.repo.clone(),
                kind: kind_name(kind),
                after: after.clone(),
            })?;
            let Response::Names { names, more } = reply else {
                return Err(unexpected());
            };
            if names.is_empty() {
                break;
            }
            after = names.last().cloned();
            out.extend(names);
            if !more {
                break;
            }
        }
        Ok(out)
    }

    fn delete(&self, kind: Kind, name: &str) -> AppResult<()> {
        let reply = self.call(Request::VaultDelete {
            repo: self.repo.clone(),
            kind: kind_name(kind),
            name: name.to_string(),
        })?;
        match reply {
            Response::Done => Ok(()),
            _ => Err(unexpected()),
        }
    }
}
