use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tokio::runtime::Handle;
use uuid::Uuid;

use super::file_cmds::cache_root;
use super::fs_cmds::remote_call;
use crate::backup::engine::{self, Progress};
use crate::backup::jobs::{BackupJob, JobStore};
use crate::backup::remote_store::RemoteBlobStore;
use crate::backup::repo::Repo;
use crate::backup::snapshot::{FileVersion, Snapshot, SnapshotSummary};
use crate::backup::source::{LocalSource, RemoteSource, Source};
use crate::backup::store::{BlobStore, LocalBlobStore};
use crate::backup::vault;
use crate::cache::lru::file_name_of;
use crate::crypto::keys::random32;
use crate::error::{AppError, AppResult};
use crate::fs::{browser, opener};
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
    /// Le dépôt est accessible (toujours vrai pour le Parachute ; pour le Coffre-fort, l'hôte
    /// doit être connecté).
    pub connected: bool,
    pub rel_path: String,
    pub versions: Vec<FileVersion>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultInfo {
    pub allowed: bool,
    pub used: u64,
    pub quota: u64,
    pub message: Option<String>,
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

/// Ouvre le dépôt d'un backup : un dossier local (Parachute) ou le stockage chez l'hôte
/// (Coffre-fort). À appeler depuis une commande asynchrone.
fn open_repo(state: &AppState, job: &BackupJob) -> AppResult<Repo> {
    let master = key_from_hex(&job.key)
        .ok_or_else(|| AppError::Remote("Clé de backup illisible".into()))?;
    let store: Box<dyn BlobStore> = if job.kind == "vault" {
        let session = state.net.find_remote_by_host(&job.host_id).ok_or_else(|| {
            AppError::Remote(format!(
                "Connectez-vous d'abord à « {} » : votre coffre-fort est stocké chez lui",
                job.host_name
            ))
        })?;
        Box::new(RemoteBlobStore::new(Handle::current(), session, job.id.clone()))
    } else {
        Box::new(LocalBlobStore::new(data_dir().join("backups").join(&job.id)))
    };
    Ok(Repo::new(store, &master))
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

fn unexpected() -> AppError {
    AppError::Remote("Réponse inattendue de l'hôte".into())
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
        _ => return Err(unexpected()),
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

/// L'hôte accepte-t-il mon Coffre-fort ? Quel quota, quel espace utilisé ?
#[tauri::command]
pub async fn vault_info(state: State<'_, AppState>, session: String) -> AppResult<VaultInfo> {
    match remote_call(&state, &session, Request::VaultUsage).await {
        Ok(Response::Usage { used, quota }) => Ok(VaultInfo {
            allowed: true,
            used,
            quota,
            message: None,
        }),
        Ok(_) => Err(unexpected()),
        Err(AppError::Remote(message)) => Ok(VaultInfo {
            allowed: false,
            used: 0,
            quota: 0,
            message: Some(message),
        }),
        Err(e) => Err(e),
    }
}

/// Configure un backup « Coffre-fort » : un dossier de CE PC (chemin relatif au disque personnel)
/// sauvegardé chiffré chez l'hôte auquel on est connecté.
#[tauri::command]
pub async fn create_vault_backup(
    state: State<'_, AppState>,
    session: String,
    path: String,
    keep: Option<u32>,
) -> AppResult<BackupJobInfo> {
    let remote = state
        .net
        .get_remote(&session)
        .ok_or_else(|| AppError::Remote("Session introuvable ou fermée".into()))?;

    // L'hôte doit avoir autorisé le Coffre-fort pour cet appareil.
    match remote_call(&state, &session, Request::VaultUsage).await? {
        Response::Usage { .. } => {}
        _ => return Err(unexpected()),
    }

    let full = browser::resolve(&state.root, &path)?;
    if !full.is_dir() {
        return Err(AppError::Remote("Seuls les dossiers peuvent être sauvegardés".into()));
    }

    if let Some(existing) = state.jobs.find("vault", &remote.host_id, &path) {
        return Ok(info(&state, &existing));
    }

    let folder = if path.is_empty() {
        "Disque local".to_string()
    } else {
        file_name_of(&path)
    };
    let job = BackupJob {
        id: Uuid::new_v4().to_string(),
        kind: "vault".into(),
        name: format!("{folder} → {}", remote.name),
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

    let repo = open_repo(&state, &job)?;
    let handle = Handle::current();
    let app_cb = app.clone();
    let id_cb = job_id.clone();
    let kind = job.kind.clone();
    let label = job.name.clone();
    let source_path = job.source.clone();
    let keep = job.keep as usize;
    let root = state.root.clone();
    // Ne jamais sauvegarder les données de l'application elle-même.
    let excludes = vec![
        data_dir(),
        state.root.join("Restaurations LAN Explorer"),
        cache_root(&app)?,
    ];

    let outcome = tokio::task::spawn_blocking(move || -> AppResult<Snapshot> {
        let source: Box<dyn Source> = if kind == "vault" {
            let dir = browser::resolve(&root, &source_path)?;
            Box::new(LocalSource::new(dir, excludes))
        } else {
            Box::new(RemoteSource::new(handle, session, source_path.clone()))
        };
        let mut cb = |p: &Progress| {
            let _ = app_cb.emit("backup-progress", progress_payload(&id_cb, p));
        };
        engine::run(&repo, source.as_ref(), &label, &source_path, keep, &mut cb)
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

/// Supprime le backup, ses snapshots, ses données et sa clé. Pour un Coffre-fort, les données
/// stockées chez l'hôte sont aussi supprimées si l'hôte est connecté.
#[tauri::command]
pub async fn delete_backup(state: State<'_, AppState>, job_id: String) -> AppResult<()> {
    if state.jobs.is_running(&job_id) {
        return Err(AppError::Remote("Ce backup est en cours d'exécution".into()));
    }
    let Some(job) = state.jobs.remove(&job_id) else {
        return Ok(());
    };
    if job.kind == "vault" {
        if let Some(session) = state.net.find_remote_by_host(&job.host_id) {
            let _ = session
                .request(&Request::VaultDeleteRepo {
                    repo: job.id.clone(),
                })
                .await;
        }
    } else {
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
    let repo = open_repo(&state, &job)?;
    let snapshots = tokio::task::spawn_blocking(move || repo.list_snapshots())
        .await
        .map_err(join_err)??;
    Ok(snapshots.iter().map(|s| s.summary()).collect())
}

/// Restaure un snapshot (ou seulement `only`) dans « Restaurations LAN Explorer » et ouvre le
/// dossier. Parachute : ne nécessite pas l'hôte. Coffre-fort : l'hôte doit être connecté.
#[tauri::command]
pub async fn restore_snapshot(
    app: AppHandle,
    state: State<'_, AppState>,
    job_id: String,
    snapshot_id: String,
    only: Option<String>,
) -> AppResult<String> {
    let job = job_or_err(&state, &job_id)?;
    let repo = open_repo(&state, &job)?;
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
    let repo = open_repo(&state, &job)?;
    tokio::task::spawn_blocking(move || -> AppResult<()> {
        repo.delete_snapshot(&snapshot_id)?;
        repo.prune()?;
        Ok(())
    })
    .await
    .map_err(join_err)??;
    Ok(())
}

/// Statut de sauvegarde d'un fichier ou dossier, avec son historique :
/// - consulté dans une session : backups Parachute de cet hôte ;
/// - consulté sur ce PC : backups Coffre-fort de ce dossier.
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

    let (kind, host_filter) = match &session {
        Some(id) => {
            let Some(remote) = state.net.get_remote(id) else {
                return Ok(empty);
            };
            ("parachute", Some(remote.host_id.clone()))
        }
        None => ("vault", None),
    };

    // Le backup le plus précis (dossier source le plus profond) qui contient ce chemin.
    let job = state
        .jobs
        .list()
        .into_iter()
        .filter(|j| {
            j.kind == kind
                && covers(&j.source, &path)
                && host_filter.as_ref().map_or(true, |h| &j.host_id == h)
        })
        .max_by_key(|j| j.source.len());
    let Some(job) = job else { return Ok(empty) };

    let rel_path = strip_scope(&job.source, &path);
    let accessible = job.kind == "parachute" || state.net.find_remote_by_host(&job.host_id).is_some();
    let versions = if accessible {
        let repo = open_repo(&state, &job)?;
        let rel = rel_path.clone();
        tokio::task::spawn_blocking(move || engine::file_versions(&repo, &rel, 30))
            .await
            .map_err(join_err)??
    } else {
        vec![]
    };

    Ok(BackupStatus {
        covered: true,
        job_id: Some(job.id.clone()),
        job_name: Some(job.name.clone()),
        last_run: job.last_run,
        connected: accessible,
        rel_path,
        versions,
    })
}

/// Ouvre le dossier des données chiffrées d'un backup Parachute.
#[tauri::command]
pub fn open_backup_folder(state: State<'_, AppState>, job_id: String) -> AppResult<String> {
    let job = job_or_err(&state, &job_id)?;
    if job.kind == "vault" {
        return Err(AppError::Remote(
            "Les données d'un coffre-fort sont stockées chez l'hôte, chiffrées".into(),
        ));
    }
    let dir = data_dir().join("backups").join(&job.id);
    opener::open_with_system(&dir)?;
    Ok(dir.to_string_lossy().into_owned())
}

// ------------------------------------------------- côté hôte : gérer les coffres

/// Espace occupé sur ce PC par le Coffre-fort d'un appareil.
#[tauri::command]
pub async fn vault_usage(device_id: String) -> AppResult<u64> {
    let root = vault::vault_root(&device_id)?;
    tokio::task::spawn_blocking(move || vault::dir_size(&root))
        .await
        .map_err(join_err)
}

/// Supprime toutes les sauvegardes qu'un appareil a stockées sur ce PC.
#[tauri::command]
pub async fn delete_vault(device_id: String) -> AppResult<()> {
    let root = vault::vault_root(&device_id)?;
    let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(root)).await;
    Ok(())
}
