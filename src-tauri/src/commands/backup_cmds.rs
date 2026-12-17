use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use super::fs_cmds::remote_call;
use crate::backup::engine::{self, Progress};
use crate::backup::jobs::{BackupJob, JobStore};
use crate::backup::repo::Repo;
use crate::backup::snapshot::{FileVersion, SnapshotSummary};
use crate::backup::source::RemoteSource;
use crate::backup::store::LocalBlobStore;
use crate::cache::lru::file_name_of;
use crate::crypto::keys::random32;
use crate::error::{AppError, AppResult};
use crate::fs::opener;
use crate::network::permissions::strip_scope;
use crate::network::protocol::{Request, Response};
use crate::network::trust::{key_from_hex, now_secs, to_hex};
use crate::state::{data_dir, AppState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupJobInfo {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub host_id: String,
    pub host_name: String,
    pub source: String,
    pub keep: u32,
    pub created: u64,
    pub last_run: Option<u64>,
    pub last_error: Option<String>,
    /// L'hôte est actuellement connecté (condition pour lancer un backup).
    pub connected: bool,
    pub running: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRunResult {
    pub snapshot_id: String,
    pub files: u64,
    pub bytes: u64,
    pub new_bytes: u64,
    pub skipped: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProgressPayload {
    job_id: String,
    phase: String,
    done_files: u64,
    total_files: u64,
    done_bytes: u64,
    total_bytes: u64,
    current: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FinishedPayload {
    job_id: String,
    ok: bool,
    message: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    pub covered: bool,
    pub job_id: Option<String>,
    pub job_name: Option<String>,
    pub last_run: Option<u64>,
    pub connected: bool,
    pub rel_path: String,
    pub versions: Vec<FileVersion>,
}

/// Libère l'état « en cours » même en cas d'erreur.
struct RunGuard {
    store: Arc<JobStore>,
    id: String,
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        self.store.finish(&self.id);
    }
}

fn info(state: &AppState, job: &BackupJob) -> BackupJobInfo {
    BackupJobInfo {
        id: job.id.clone(),
        kind: job.kind.clone(),
        name: job.name.clone(),
        host_id: job.host_id.clone(),
        host_name: job.host_name.clone(),
        source: job.source.clone(),
        keep: job.keep,
        created: job.created,
        last_run: job.last_run,
        last_error: job.last_error.clone(),
        connected: state.net.find_remote_by_host(&job.host_id).is_some(),
        running: state.jobs.is_running(&job.id),
    }
}

fn job_or_err(state: &AppState, id: &str) -> AppResult<BackupJob> {
    state
        .jobs
        .get(id)
        .ok_or_else(|| AppError::Remote("Backup introuvable".into()))
}

fn open_repo(job: &BackupJob) -> AppResult<Repo> {
    let master = key_from_hex(&job.key)
        .ok_or_else(|| AppError::Remote("Clé de backup illisible".into()))?;
    let dir = data_dir().join("backups").join(&job.id);
    Ok(Repo::new(Box::new(LocalBlobStore::new(dir)), &master))
}

fn progress_payload(job_id: &str, p: &Progress) -> ProgressPayload {
    ProgressPayload {
        job_id: job_id.to_string(),
        phase: p.phase.to_string(),
        done_files: p.done_files,
        total_files: p.total_files,
        done_bytes: p.done_bytes,
        total_bytes: p.total_bytes,
        current: p.current.clone(),
    }
}

fn join_err(e: tokio::task::JoinError) -> AppError {
    AppError::Net(e.to_string())
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c })
        .collect()
}

fn covers(source: &str, path: &str) -> bool {
    source.is_empty() || path == source || path.starts_with(&format!("{source}/"))
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> Vec<BackupJobInfo> {
    let mut list: Vec<BackupJobInfo> = state.jobs.list().iter().map(|j| info(&state, j)).collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

/// Configure un backup « Parachute » d'un dossier de l'hôte auquel on est connecté.
#[tauri::command]
pub async fn create_backup(
    state: State<'_, AppState>,
    session: String,
    path: String,
    keep: Option<u32>,
) -> AppResult<BackupJobInfo> {
    let remote = state
        .net
        .get_remote(&session)
        .ok_or_else(|| AppError::Remote("Session introuvable ou fermée".into()))?;

    let props = match remote_call(&state, &session, Request::Properties { path: path.clone() }).await? {
        Response::Props { props } => props,
        _ => return Err(AppError::Remote("Réponse inattendue de l'hôte".into())),
    };
    if !props.is_dir {
        return Err(AppError::Remote("Seuls les dossiers peuvent être sauvegardés".into()));
    }

    if let Some(existing) = state.jobs.find("parachute", &remote.host_id, &path) {
        return Ok(info(&state, &existing));
    }

    let folder = if path.is_empty() {
        "Disque de l'hôte".to_string()
    } else {
        file_name_of(&path)
    };
    let job = BackupJob {
        id: Uuid::new_v4().to_string(),
        kind: "parachute".into(),
        name: format!("{folder} ({})", remote.name),
        host_id: remote.host_id.clone(),
        host_name: remote.name.clone(),
        source: path,
        key: to_hex(&random32()),
        keep: keep.unwrap_or(10).clamp(1, 100),
        created: now_secs(),
        last_run: None,
        last_error: None,
    };
    state.jobs.add(job.clone());
    Ok(info(&state, &job))
}

/// Lance (ou relance) un backup : crée un nouveau snapshot incrémental.
#[tauri::command]
pub async fn run_backup(
    app: AppHandle,
    state: State<'_, AppState>,
    job_id: String,
) -> AppResult<BackupRunResult> {
    let job = job_or_err(&state, &job_id)?;
    let session = state.net.find_remote_by_host(&job.host_id).ok_or_else(|| {
        AppError::Remote(format!(
            "Connectez-vous d'abord à « {} » pour lancer ce backup",
            job.host_name
        ))
    })?;
    if !state.jobs.try_start(&job_id) {
        return Err(AppError::Remote("Ce backup est déjà en cours".into()));
    }
    let _guard = RunGuard {
        store: state.jobs.clone(),
        id: job_id.clone(),
    };

    let repo = open_repo(&job)?;
    let handle = tokio::runtime::Handle::current();
    let app_cb = app.clone();
    let id_cb = job_id.clone();
    let label = job.name.clone();
    let source_path = job.source.clone();
    let keep = job.keep as usize;

    let outcome = tokio::task::spawn_blocking(move || {
        let source = RemoteSource::new(handle, session, source_path.clone());
        let mut cb = |p: &Progress| {
            let _ = app_cb.emit("backup-progress", progress_payload(&id_cb, p));
        };
        engine::run(&repo, &source, &label, &source_path, keep, &mut cb)
    })
    .await
    .map_err(join_err)?;

    match outcome {
        Ok(snapshot) => {
            state.jobs.set_result(&job_id, None);
            let _ = app.emit(
                "backup-finished",
                FinishedPayload {
                    job_id: job_id.clone(),
                    ok: true,
                    message: "Sauvegarde terminée".into(),
                },
            );
            Ok(BackupRunResult {
                snapshot_id: snapshot.id,
                files: snapshot.stats.files,
                bytes: snapshot.stats.bytes,
                new_bytes: snapshot.stats.new_bytes,
                skipped: snapshot.stats.skipped,
            })
        }
        Err(e) => {
            state.jobs.set_result(&job_id, Some(e.to_string()));
            let _ = app.emit(
                "backup-finished",
                FinishedPayload {
                    job_id: job_id.clone(),
                    ok: false,
                    message: e.to_string(),
                },
            );
            Err(e)
        }
    }
}

/// Supprime le backup, ses snapshots, ses données et sa clé.
#[tauri::command]
pub async fn delete_backup(state: State<'_, AppState>, job_id: String) -> AppResult<()> {
    if state.jobs.is_running(&job_id) {
        return Err(AppError::Remote("Ce backup est en cours d'exécution".into()));
    }
    if let Some(job) = state.jobs.remove(&job_id) {
        let dir = data_dir().join("backups").join(&job.id);
        let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(dir)).await;
    }
    Ok(())
}

#[tauri::command]
pub async fn list_snapshots(
    state: State<'_, AppState>,
    job_id: String,
) -> AppResult<Vec<SnapshotSummary>> {
    let job = job_or_err(&state, &job_id)?;
    let repo = open_repo(&job)?;
    let snapshots = tokio::task::spawn_blocking(move || repo.list_snapshots())
        .await
        .map_err(join_err)??;
    Ok(snapshots.iter().map(|s| s.summary()).collect())
}

/// Restaure un snapshot (ou seulement `only`) dans « Restaurations LAN Explorer » et ouvre le
/// dossier. Ne nécessite pas que l'hôte soit connecté.
#[tauri::command]
pub async fn restore_snapshot(
    app: AppHandle,
    state: State<'_, AppState>,
    job_id: String,
    snapshot_id: String,
    only: Option<String>,
) -> AppResult<String> {
    let job = job_or_err(&state, &job_id)?;
    let repo = open_repo(&job)?;
    let base = state
        .root
        .join("Restaurations LAN Explorer")
        .join(sanitize(&job.name));
    let app_cb = app.clone();
    let id_cb = job_id.clone();

    let dest = tokio::task::spawn_blocking(move || -> AppResult<PathBuf> {
        let snapshot = repo.get_snapshot(&snapshot_id)?;
        let dest = base.join(engine::utc_stamp(snapshot.created));
        std::fs::create_dir_all(&dest)?;
        let mut cb = |p: &Progress| {
            let _ = app_cb.emit("backup-progress", progress_payload(&id_cb, p));
        };
        engine::restore(&repo, &snapshot, &dest, only.as_deref(), &mut cb)?;
        Ok(dest)
    })
    .await
    .map_err(join_err)??;

    let _ = app.emit(
        "backup-finished",
        FinishedPayload {
            job_id,
            ok: true,
            message: "Restauration terminée".into(),
        },
    );
    let _ = opener::open_with_system(&dest);
    Ok(dest.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn delete_snapshot(
    state: State<'_, AppState>,
    job_id: String,
    snapshot_id: String,
) -> AppResult<()> {
    let job = job_or_err(&state, &job_id)?;
    let repo = open_repo(&job)?;
    tokio::task::spawn_blocking(move || -> AppResult<()> {
        repo.delete_snapshot(&snapshot_id)?;
        repo.prune()?;
        Ok(())
    })
    .await
    .map_err(join_err)??;
    Ok(())
}

/// Statut de sauvegarde d'un fichier ou dossier consulté dans une session, avec son historique.
#[tauri::command]
pub async fn backup_status(
    state: State<'_, AppState>,
    session: Option<String>,
    path: String,
) -> AppResult<BackupStatus> {
    let empty = BackupStatus {
        covered: false,
        job_id: None,
        job_name: None,
        last_run: None,
        connected: false,
        rel_path: String::new(),
        versions: vec![],
    };
    let Some(id) = session else { return Ok(empty) };
    let Some(remote) = state.net.get_remote(&id) else {
        return Ok(empty);
    };

    // Le backup le plus précis (dossier source le plus profond) qui contient ce chemin.
    let job = state
        .jobs
        .list()
        .into_iter()
        .filter(|j| j.kind == "parachute" && j.host_id == remote.host_id && covers(&j.source, &path))
        .max_by_key(|j| j.source.len());
    let Some(job) = job else { return Ok(empty) };

    let rel_path = strip_scope(&job.source, &path);
    let repo = open_repo(&job)?;
    let rel = rel_path.clone();
    let versions = tokio::task::spawn_blocking(move || engine::file_versions(&repo, &rel, 30))
        .await
        .map_err(join_err)??;

    Ok(BackupStatus {
        covered: true,
        job_id: Some(job.id.clone()),
        job_name: Some(job.name.clone()),
        last_run: job.last_run,
        connected: true,
        rel_path,
        versions,
    })
}

/// Ouvre le dossier des données chiffrées d'un backup et renvoie son chemin.
#[tauri::command]
pub fn open_backup_folder(state: State<'_, AppState>, job_id: String) -> AppResult<String> {
    let job = job_or_err(&state, &job_id)?;
    let dir = data_dir().join("backups").join(&job.id);
    opener::open_with_system(&dir)?;
    Ok(dir.to_string_lossy().into_owned())
}
