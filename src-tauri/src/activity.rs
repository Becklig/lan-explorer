//! Journal d'activité de l'hôte : qui a créé, modifié ou supprimé quoi, et quand.
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::network::trust::now_secs;

/// Nom utilisé dans le journal pour les actions faites par l'hôte lui-même.
pub const HOST_ACTOR: &str = "Hôte";

/// On ne relit que les 8 derniers Mo du journal.
const MAX_READ: u64 = 8 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub time: u64,
    pub actor: String,
    /// « create », « mkdir », « modify » ou « delete ».
    pub action: String,
    /// Chemin relatif au dossier partagé.
    pub path: String,
    pub is_dir: bool,
}

pub struct Journal {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Journal {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            lock: Mutex::new(()),
        }
    }

    pub fn record(&self, actor: &str, action: &str, path: &str, is_dir: bool) {
        let _guard = self.lock.lock().unwrap();
        let event = ActivityEvent {
            time: now_secs(),
            actor: actor.to_string(),
            action: action.to_string(),
            path: path.to_string(),
            is_dir,
        };
        let Ok(mut line) = serde_json::to_string(&event) else {
            return;
        };
        line.push('\n');
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&self.path) {
            let _ = file.write_all(line.as_bytes());
        }
    }

    /// Événements du plus ancien au plus récent.
    fn read_all(&self) -> Vec<ActivityEvent> {
        let _guard = self.lock.lock().unwrap();
        let Ok(mut file) = std::fs::File::open(&self.path) else {
            return Vec::new();
        };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mut truncated = false;
        if len > MAX_READ {
            if file.seek(SeekFrom::Start(len - MAX_READ)).is_err() {
                return Vec::new();
            }
            truncated = true;
        }
        let mut bytes = Vec::new();
        if file.read_to_end(&mut bytes).is_err() {
            return Vec::new();
        }
        let text = String::from_utf8_lossy(&bytes);
        let mut lines = text.lines();
        if truncated {
            // La première ligne est probablement coupée.
            lines.next();
        }
        lines.filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    /// Événements concernant un chemin, du plus récent au plus ancien.
    pub fn for_path(&self, path: &str, limit: usize) -> Vec<ActivityEvent> {
        let mut events: Vec<ActivityEvent> =
            self.read_all().into_iter().filter(|e| e.path == path).collect();
        events.reverse();
        events.truncate(limit);
        events
    }

    /// Les derniers événements, du plus récent au plus ancien.
    pub fn recent(&self, limit: usize) -> Vec<ActivityEvent> {
        let mut events = self.read_all();
        events.reverse();
        events.truncate(limit);
        events
    }
}
