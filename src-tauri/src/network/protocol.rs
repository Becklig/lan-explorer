use serde::{Deserialize, Serialize};

use crate::commands::properties_cmds::Properties;
use crate::fs::browser::FileEntry;
use crate::fs::places::Place;

/// Clé remise à l'invité au premier appairage, pour se reconnecter sans PIN.
#[derive(Clone, Serialize, Deserialize)]
pub struct PairingGrant {
    pub device_id: String,
    pub key: String,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Hello { name: String },
    ListDir { path: String },
    Properties { path: String },
    Lock { path: String },
    Unlock { path: String },
    ReadChunk { path: String, offset: u64, len: u32 },
    /// Modification d'un fichier existant (verrou requis).
    WriteChunk {
        path: String,
        offset: u64,
        /// Données en base64.
        data: String,
        last: bool,
        base_modified: Option<u64>,
    },
    /// Création d'un dossier `name` dans `parent`.
    Mkdir { parent: String, name: String },
    /// Création d'un nouveau fichier `name` dans `parent`, par blocs.
    PutChunk {
        parent: String,
        name: String,
        offset: u64,
        data: String,
        last: bool,
    },
    /// Suppression (déplacement dans la corbeille de l'hôte), soumise à son autorisation.
    Delete { path: String },
    /// Dossiers principaux et disques accessibles.
    Places,
    Bye,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Welcome {
        host_id: String,
        host_name: String,
        write: bool,
        #[serde(default)]
        pairing: Option<PairingGrant>,
    },
    Entries { entries: Vec<FileEntry> },
    Props { props: Properties },
    Chunk { data: String, size: u64, eof: bool },
    Places { places: Vec<Place> },
    Done,
    Error { message: String },
}
