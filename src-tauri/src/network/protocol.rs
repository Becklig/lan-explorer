use serde::{Deserialize, Serialize};

use crate::commands::properties_cmds::Properties;
use crate::fs::browser::FileEntry;

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Hello { name: String },
    ListDir { path: String },
    Properties { path: String },
    Lock { path: String },
    Unlock { path: String },
    Bye,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Welcome { host_name: String, write: bool },
    Entries { entries: Vec<FileEntry> },
    Props { props: Properties },
    Done,
    Error { message: String },
}
