//! Cache disque des fichiers distants. Une entrée = un dossier contenant la copie du fichier
//! et un fichier `.base` (date/taille côté hôte vues au téléchargement + date locale de la copie).
//! La date de modification de `.base` sert d'horloge « dernière utilisation » pour le LRU.
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const BASE_FILE: &str = ".base";

pub struct Base {
    pub remote_modified: u64,
    pub remote_size: u64,
    pub local_modified: u64,
}

pub fn entry_dir(root: &Path, host: &str, path: &str) -> PathBuf {
    let digest = blake3::hash(format!("{host}\u{0}{path}").as_bytes()).to_hex();
    root.join(&digest.as_str()[..32])
}

pub fn file_name_of(path: &str) -> String {
    path.rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("fichier")
        .to_string()
}

/// Date de modification locale en millisecondes.
pub fn local_mtime(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn read_base(entry: &Path) -> Option<Base> {
    let text = fs::read_to_string(entry.join(BASE_FILE)).ok()?;
    let mut parts = text.split_whitespace().map(|s| s.parse::<u64>());
    Some(Base {
        remote_modified: parts.next()?.ok()?,
        remote_size: parts.next()?.ok()?,
        local_modified: parts.next()?.ok()?,
    })
}

pub fn write_base(entry: &Path, base: &Base) -> std::io::Result<()> {
    fs::create_dir_all(entry)?;
    fs::write(
        entry.join(BASE_FILE),
        format!("{} {} {}", base.remote_modified, base.remote_size, base.local_modified),
    )
}

/// Marque l'entrée comme utilisée à l'instant.
pub fn touch(entry: &Path) {
    if let Ok(file) = OpenOptions::new().write(true).open(entry.join(BASE_FILE)) {
        let _ = file.set_modified(SystemTime::now());
    }
}

fn data_file(entry: &Path) -> Option<PathBuf> {
    fs::read_dir(entry)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            p.is_file() && name != BASE_FILE && !name.ends_with(".part")
        })
}

/// Vrai si la copie locale a été modifiée depuis son téléchargement (modifications non envoyées).
pub fn is_dirty_entry(entry: &Path) -> bool {
    match (read_base(entry), data_file(entry)) {
        (Some(base), Some(file)) => local_mtime(&file) != base.local_modified,
        _ => false,
    }
}

/// Vrai si la copie en cache correspond à la version actuelle de l'hôte.
pub fn is_fresh(entry: &Path, name: &str, remote_modified: u64, remote_size: u64) -> bool {
    match read_base(entry) {
        Some(base) => {
            entry.join(name).is_file()
                && base.remote_modified == remote_modified
                && base.remote_size == remote_size
        }
        None => false,
    }
}

pub fn set_readonly(path: &Path, readonly: bool) {
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        perms.set_readonly(readonly);
        let _ = fs::set_permissions(path, perms);
    }
}

fn dir_size(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0)
}

fn entries(root: &Path) -> Vec<PathBuf> {
    fs::read_dir(root)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default()
}

pub fn total_size(root: &Path) -> u64 {
    entries(root).iter().map(|e| dir_size(e)).sum()
}

pub fn remove_entry(entry: &Path) {
    if let Ok(rd) = fs::read_dir(entry) {
        for file in rd.flatten() {
            set_readonly(&file.path(), false);
        }
    }
    let _ = fs::remove_dir_all(entry);
}

/// Vide tout le cache (y compris les copies avec modifications non envoyées).
pub fn clear(root: &Path) {
    for entry in entries(root) {
        remove_entry(&entry);
    }
}

/// Supprime les entrées les moins récemment utilisées jusqu'à repasser sous `limit` octets.
/// L'entrée `keep` et les copies avec modifications non envoyées sont toujours conservées.
pub fn evict(root: &Path, limit: u64, keep: &Path) {
    let mut items: Vec<(PathBuf, u64, SystemTime)> = entries(root)
        .into_iter()
        .filter(|e| e.as_path() != keep)
        .map(|e| {
            let used = fs::metadata(e.join(BASE_FILE))
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            let size = dir_size(&e);
            (e, size, used)
        })
        .collect();

    let mut total: u64 = items.iter().map(|i| i.1).sum::<u64>() + dir_size(keep);
    items.sort_by_key(|i| i.2);

    for (entry, size, _) in items {
        if total <= limit {
            break;
        }
        if is_dirty_entry(&entry) {
            continue;
        }
        remove_entry(&entry);
        total = total.saturating_sub(size);
    }
}
