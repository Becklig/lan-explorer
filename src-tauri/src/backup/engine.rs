//! Sauvegarde incrémentale, restauration, rétention et historique.
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

use uuid::Uuid;

use super::chunker::{split, SEGMENT};
use super::repo::Repo;
use super::snapshot::{Entry, FileVersion, Snapshot, Stats};
use super::source::{ScanItem, Source};
use crate::error::{AppError, AppResult};
use crate::network::trust::now_secs;

pub struct Progress {
    pub phase: &'static str,
    pub done_files: u64,
    pub total_files: u64,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub current: String,
}

struct Tracker<'a> {
    total_files: u64,
    total_bytes: u64,
    done_files: u64,
    done_bytes: u64,
    current: String,
    last_emit: Instant,
    cb: &'a mut dyn FnMut(&Progress),
}

impl<'a> Tracker<'a> {
    fn new(total_files: u64, total_bytes: u64, cb: &'a mut dyn FnMut(&Progress)) -> Self {
        Self {
            total_files,
            total_bytes,
            done_files: 0,
            done_bytes: 0,
            current: String::new(),
            last_emit: Instant::now(),
            cb,
        }
    }

    fn emit(&mut self, phase: &'static str, force: bool) {
        if !force && self.last_emit.elapsed() < Duration::from_millis(200) {
            return;
        }
        self.last_emit = Instant::now();
        let progress = Progress {
            phase,
            done_files: self.done_files,
            total_files: self.total_files,
            done_bytes: self.done_bytes,
            total_bytes: self.total_bytes,
            current: self.current.clone(),
        };
        (self.cb)(&progress);
    }

    fn advance(&mut self, phase: &'static str, bytes: u64) {
        self.done_bytes += bytes;
        self.emit(phase, false);
    }
}

fn backup_file(
    repo: &Repo,
    source: &dyn Source,
    item: &ScanItem,
    buf: &mut [u8],
    stats: &mut Stats,
    tracker: &mut Tracker<'_>,
) -> AppResult<(Vec<String>, u64)> {
    let mut chunks = Vec::new();
    let mut offset = 0u64;
    loop {
        let n = source.read_at(&item.path, offset, buf)?;
        if n == 0 {
            break;
        }
        for (start, length) in split(&buf[..n]) {
            let data = &buf[start..start + length];
            let (id, stored) = repo.put_chunk(data)?;
            match stored {
                Some(bytes) => {
                    stats.new_chunks += 1;
                    stats.new_bytes += bytes;
                }
                None => stats.reused_chunks += 1,
            }
            chunks.push(id);
            tracker.advance("copy", data.len() as u64);
        }
        offset += n as u64;
        if n < buf.len() {
            break;
        }
    }
    Ok((chunks, offset))
}

/// Crée un snapshot du dossier fourni par `source`. Les fichiers inchangés depuis le snapshot
/// précédent (même taille, même date) ne sont ni relus ni retéléchargés.
pub fn run(
    repo: &Repo,
    source: &dyn Source,
    label: &str,
    source_path: &str,
    keep: usize,
    cb: &mut dyn FnMut(&Progress),
) -> AppResult<Snapshot> {
    let items = source.scan()?;
    let total_files = items.iter().filter(|i| !i.is_dir).count() as u64;
    let total_bytes: u64 = items.iter().map(|i| i.size).sum();
    let mut tracker = Tracker::new(total_files, total_bytes, cb);
    tracker.emit("scan", true);

    repo.load_index()?;
    let previous = repo.list_snapshots()?.into_iter().next();
    let prev: HashMap<&str, &Entry> = match &previous {
        Some(snapshot) => snapshot
            .entries
            .iter()
            .map(|e| (e.path.as_str(), e))
            .collect(),
        None => HashMap::new(),
    };

    let mut buf = vec![0u8; SEGMENT];
    let mut entries: Vec<Entry> = Vec::with_capacity(items.len());
    let mut stats = Stats::default();

    for item in &items {
        tracker.current = item.path.clone();

        if item.is_dir {
            stats.dirs += 1;
            entries.push(Entry {
                path: item.path.clone(),
                kind: "dir".into(),
                size: 0,
                modified: item.modified,
                chunks: vec![],
            });
            continue;
        }

        if let Some(old) = prev.get(item.path.as_str()) {
            if old.kind == "file"
                && old.size == item.size
                && old.modified == item.modified
                && old.chunks.iter().all(|c| repo.has_chunk(c))
            {
                stats.files += 1;
                stats.unchanged_files += 1;
                stats.bytes += old.size;
                entries.push((*old).clone());
                tracker.done_files += 1;
                tracker.advance("copy", item.size);
                continue;
            }
        }

        match backup_file(repo, source, item, &mut buf, &mut stats, &mut tracker) {
            Ok((chunks, read)) => {
                stats.files += 1;
                stats.bytes += read;
                entries.push(Entry {
                    path: item.path.clone(),
                    kind: "file".into(),
                    size: read,
                    modified: item.modified,
                    chunks,
                });
            }
            // Connexion coupée : on arrête tout, le snapshot serait incomplet.
            Err(AppError::Remote(m)) if m.contains("Connexion perdue") => {
                return Err(AppError::Remote(m))
            }
            // Fichier illisible côté hôte (droits…) : on le saute et on continue.
            Err(AppError::Remote(_)) => stats.skipped += 1,
            // Erreur d'écriture du dépôt (disque plein…) : on arrête.
            Err(e) => return Err(e),
        }
        tracker.done_files += 1;
    }

    let snapshot = Snapshot {
        id: Uuid::new_v4().simple().to_string(),
        created: now_secs(),
        label: label.to_string(),
        source: source_path.to_string(),
        entries,
        stats,
    };
    repo.put_snapshot(&snapshot)?;
    apply_retention(repo, keep)?;
    tracker.emit("done", true);
    Ok(snapshot)
}

/// Ne garde que les `keep` snapshots les plus récents, puis supprime les blocs orphelins.
pub fn apply_retention(repo: &Repo, keep: usize) -> AppResult<()> {
    let snapshots = repo.list_snapshots()?;
    for old in snapshots.iter().skip(keep.max(1)) {
        repo.delete_snapshot(&old.id)?;
    }
    repo.prune()?;
    Ok(())
}

fn safe_join(dest: &Path, rel: &str) -> AppResult<PathBuf> {
    let mut out = dest.to_path_buf();
    for component in Path::new(rel).components() {
        match component {
            Component::Normal(part) => out.push(part),
            _ => return Err(AppError::InvalidPath),
        }
    }
    Ok(out)
}

/// Restaure un snapshot (ou seulement `only`, un fichier ou un sous-dossier) dans `dest`.
pub fn restore(
    repo: &Repo,
    snapshot: &Snapshot,
    dest: &Path,
    only: Option<&str>,
    cb: &mut dyn FnMut(&Progress),
) -> AppResult<()> {
    let selected: Vec<&Entry> = snapshot
        .entries
        .iter()
        .filter(|e| match only {
            None | Some("") => true,
            Some(prefix) => e.path == prefix || e.path.starts_with(&format!("{prefix}/")),
        })
        .collect();

    let total_files = selected.iter().filter(|e| e.kind == "file").count() as u64;
    let total_bytes: u64 = selected.iter().map(|e| e.size).sum();
    let mut tracker = Tracker::new(total_files, total_bytes, cb);
    tracker.emit("restore", true);

    for entry in selected {
        tracker.current = entry.path.clone();
        let target = safe_join(dest, &entry.path)?;
        if entry.kind == "dir" {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = File::create(&target)?;
        for id in &entry.chunks {
            let data = repo.get_chunk(id)?;
            file.write_all(&data)?;
            tracker.advance("restore", data.len() as u64);
        }
        drop(file);
        if let Some(modified) = entry.modified {
            if let Ok(file) = OpenOptions::new().write(true).open(&target) {
                let _ = file.set_modified(UNIX_EPOCH + Duration::from_secs(modified));
            }
        }
        tracker.done_files += 1;
    }
    tracker.emit("done", true);
    Ok(())
}

/// Historique d'un fichier ou dossier (`rel` vide = tout le dossier sauvegardé).
pub fn file_versions(repo: &Repo, rel: &str, limit: usize) -> AppResult<Vec<FileVersion>> {
    let mut out = Vec::new();
    for snapshot in repo.list_snapshots()? {
        if out.len() >= limit {
            break;
        }
        if rel.is_empty() {
            out.push(FileVersion {
                snapshot_id: snapshot.id.clone(),
                created: snapshot.created,
                size: snapshot.stats.bytes,
                modified: None,
                is_dir: true,
            });
        } else if let Some(entry) = snapshot.entries.iter().find(|e| e.path == rel) {
            out.push(FileVersion {
                snapshot_id: snapshot.id.clone(),
                created: snapshot.created,
                size: entry.size,
                modified: entry.modified,
                is_dir: entry.kind == "dir",
            });
        }
    }
    Ok(out)
}

/// Date UTC lisible pour nommer les dossiers de restauration : 2026-12-16_143005Z.
pub fn utc_stamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}_{h:02}{mi:02}{s:02}Z")
}
