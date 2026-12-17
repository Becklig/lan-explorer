use serde::{Deserialize, Serialize};

use crate::commands::properties_cmds::Properties;
use crate::fs::browser::FileEntry;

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
    WriteChunk {
        path: String,
        offset: u64,
        /// Données en base64.
        data: String,
        last: bool,
        base_modified: Option<u64>,
    },
    /// Coffre-fort : espace utilisé et quota de l'invité.
    VaultUsage,
    /// `kind` vaut « chunk » ou « snapshot ». Les blobs sont déjà chiffrés par l'invité.
    VaultHas { repo: String, kind: String, name: String },
    VaultPut { repo: String, kind: String, name: String, data: String },
    VaultGet { repo: String, kind: String, name: String },
    VaultList { repo: String, kind: String, after: Option<String> },
    VaultDelete { repo: String, kind: String, name: String },
    VaultDeleteRepo { repo: String },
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
    Flag { value: bool },
    Blob { data: String },
    Names { names: Vec<String>, more: bool },
    Usage { used: u64, quota: u64 },
    Done,
    Error { message: String },
}
