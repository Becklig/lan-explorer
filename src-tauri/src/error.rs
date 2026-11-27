use serde::{Serialize, Serializer};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Chemin invalide ou hors du dossier partagé")]
    InvalidPath,
    #[error("Introuvable : {0}")]
    NotFound(String),
    #[error("Fichier verrouillé par {0}")]
    Locked(String),
    #[error("{0} : pas encore disponible (phase 2, réseau LAN)")]
    NotImplemented(&'static str),
    #[error("Erreur d'accès au disque : {0}")]
    Io(#[from] std::io::Error),
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
