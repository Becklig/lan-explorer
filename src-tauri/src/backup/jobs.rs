//! Liste des backups configurés (une « tâche » = un dossier d'un hôte sauvegardé chez moi).
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::network::trust::{load_list, now_secs, save_list};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupJob {
    pub id: String,
    /// « parachute » (le « vault » viendra à l'étape suivante).
    pub kind: String,
    pub name: String,
    pub host_id: String,
    pub host_name: String,
    /// Dossier de l'hôte sauvegardé, relatif à l'accès accordé à l'invité.
    pub source: String,
    /// Clé maîtresse du dépôt (hexadécimal). Sans elle, les données sont illisibles.
    pub key: String,
    /// Nombre de snapshots conservés.
    pub keep: u32,
    pub created: u64,
    pub last_run: Option<u64>,
    pub last_error: Option<String>,
}

pub struct JobStore {
    path: PathBuf,
    jobs: Mutex<Vec<BackupJob>>,
    running: Mutex<HashSet<String>>,
}

impl JobStore {
    pub fn load(path: PathBuf) -> Self {
        let mut jobs: Vec<BackupJob> = load_list(&path);
        // Le Coffre-fort a été supprimé : on ignore d'éventuelles anciennes tâches de ce type.
        jobs.retain(|j| j.kind != "vault");
        Self {
            path,
            jobs: Mutex::new(jobs),
            running: Mutex::new(HashSet::new()),
        }
    }

    pub fn add(&self, job: BackupJob) {
        let mut guard = self.jobs.lock().unwrap();
        guard.push(job);
        save_list(&self.path, &guard);
    }

    pub fn get(&self, id: &str) -> Option<BackupJob> {
        self.jobs.lock().unwrap().iter().find(|j| j.id == id).cloned()
    }

    pub fn list(&self) -> Vec<BackupJob> {
        self.jobs.lock().unwrap().clone()
    }

    pub fn find(&self, kind: &str, host_id: &str, source: &str) -> Option<BackupJob> {
        self.jobs
            .lock()
            .unwrap()
            .iter()
            .find(|j| j.kind == kind && j.host_id == host_id && j.source == source)
            .cloned()
    }

    pub fn set_result(&self, id: &str, error: Option<String>) {
        let mut guard = self.jobs.lock().unwrap();
        if let Some(job) = guard.iter_mut().find(|j| j.id == id) {
            if error.is_none() {
                job.last_run = Some(now_secs());
            }
            job.last_error = error;
        }
        save_list(&self.path, &guard);
    }

    pub fn remove(&self, id: &str) -> Option<BackupJob> {
        let mut guard = self.jobs.lock().unwrap();
        let position = guard.iter().position(|j| j.id == id)?;
        let job = guard.remove(position);
        save_list(&self.path, &guard);
        Some(job)
    }

    /// Marque la tâche comme en cours ; faux si elle l'était déjà.
    pub fn try_start(&self, id: &str) -> bool {
        self.running.lock().unwrap().insert(id.to_string())
    }

    pub fn finish(&self, id: &str) {
        self.running.lock().unwrap().remove(id);
    }

    pub fn is_running(&self, id: &str) -> bool {
        self.running.lock().unwrap().contains(id)
    }
}
