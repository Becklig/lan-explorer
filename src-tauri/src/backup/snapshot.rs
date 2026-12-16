use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Chemin relatif au dossier sauvegardé, séparateur « / ».
    pub path: String,
    /// « file » ou « dir ».
    pub kind: String,
    pub size: u64,
    pub modified: Option<u64>,
    /// Identifiants des blocs, dans l'ordre.
    pub chunks: Vec<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub files: u64,
    pub dirs: u64,
    /// Taille totale d'origine des fichiers.
    pub bytes: u64,
    pub new_chunks: u64,
    /// Octets réellement ajoutés au dépôt (compressés et chiffrés).
    pub new_bytes: u64,
    pub reused_chunks: u64,
    pub unchanged_files: u64,
    pub skipped: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub id: String,
    pub created: u64,
    pub label: String,
    pub source: String,
    pub entries: Vec<Entry>,
    pub stats: Stats,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotSummary {
    pub id: String,
    pub created: u64,
    pub label: String,
    pub source: String,
    pub files: u64,
    pub bytes: u64,
    pub new_bytes: u64,
}

impl Snapshot {
    pub fn summary(&self) -> SnapshotSummary {
        SnapshotSummary {
            id: self.id.clone(),
            created: self.created,
            label: self.label.clone(),
            source: self.source.clone(),
            files: self.stats.files,
            bytes: self.stats.bytes,
            new_bytes: self.stats.new_bytes,
        }
    }
}

/// Une version d'un fichier (ou dossier) dans l'historique.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileVersion {
    pub snapshot_id: String,
    pub created: u64,
    pub size: u64,
    pub modified: Option<u64>,
    pub is_dir: bool,
}
