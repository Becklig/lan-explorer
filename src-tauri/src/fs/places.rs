//! Disques et dossiers principaux. Un chemin « @c/Users » désigne un disque ;
//! les autres chemins sont relatifs au dossier partagé.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sysinfo::Disks;

#[derive(Clone)]
pub struct Volume {
    pub id: String,
    pub mount: PathBuf,
    pub name: String,
    pub total: u64,
    pub free: u64,
}

/// Raccourci affiché dans l'interface (dossier principal ou disque).
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// « folder » ou « drive ».
    pub kind: String,
    pub id: String,
    pub name: String,
    pub path: String,
    pub total: Option<u64>,
    pub free: Option<u64>,
    /// Accessible aux invités ayant accès à tout le disque hôte.
    pub shared: bool,
}

/// Liste des disques, mémorisée 5 secondes.
pub fn volumes() -> Vec<Volume> {
    static CACHE: Mutex<Option<(Instant, Vec<Volume>)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap();
    if let Some((at, list)) = cache.as_ref() {
        if at.elapsed() < Duration::from_secs(5) {
            return list.clone();
        }
    }
    let list = scan_volumes();
    *cache = Some((Instant::now(), list.clone()));
    list
}

fn is_user_volume(mount: &Path) -> bool {
    if cfg!(windows) {
        return true;
    }
    // Sous Linux et macOS : le système et les disques branchés, pas les partitions techniques.
    mount == Path::new("/")
        || ["/run/media", "/media", "/mnt", "/Volumes"]
            .iter()
            .any(|p| mount.starts_with(p))
}

fn volume_id(mount: &Path) -> String {
    if cfg!(windows) {
        return mount
            .to_string_lossy()
            .chars()
            .next()
            .map(|c| c.to_ascii_lowercase().to_string())
            .unwrap_or_else(|| "x".to_string());
    }
    match mount.file_name() {
        Some(name) => name.to_string_lossy().to_lowercase().replace(' ', "-"),
        None => "root".to_string(),
    }
}

fn display_name(mount: &Path, label: &str) -> String {
    if cfg!(windows) {
        let letter = mount.to_string_lossy().trim_end_matches('\\').to_string();
        let label = if label.is_empty() { "Disque local" } else { label };
        return format!("{label} ({letter})");
    }
    match mount.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => "Disque système".to_string(),
    }
}

fn scan_volumes() -> Vec<Volume> {
    let disks = Disks::new_with_refreshed_list();
    let mut out: Vec<Volume> = Vec::new();
    for disk in disks.list() {
        let mount = disk.mount_point();
        if !is_user_volume(mount) {
            continue;
        }
        // Un lecteur vide (CD, carte) ne peut pas être ouvert : on l'ignore.
        let Ok(canonical) = std::fs::canonicalize(mount) else {
            continue;
        };
        if out.iter().any(|v| v.mount == canonical) {
            continue;
        }
        let mut id = volume_id(mount);
        let mut n = 2;
        while out.iter().any(|v| v.id == id) {
            id = format!("{}-{n}", volume_id(mount));
            n += 1;
        }
        let label = disk.name().to_string_lossy().into_owned();
        out.push(Volume {
            name: display_name(mount, &label),
            id,
            mount: canonical,
            total: disk.total_space(),
            free: disk.available_space(),
        });
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

pub fn volume_base(id: &str) -> Option<PathBuf> {
    volumes().into_iter().find(|v| v.id == id).map(|v| v.mount)
}

pub fn volume_name(id: &str) -> String {
    volumes()
        .into_iter()
        .find(|v| v.id == id)
        .map(|v| v.name)
        .unwrap_or_else(|| id.to_uppercase())
}

/// « @c/Users/x » donne (« c », « Users/x »). Rien si ce n'est pas un disque existant.
pub fn split_volume(rel: &str) -> Option<(&str, &str)> {
    let rest = rel.strip_prefix('@')?;
    let (id, tail) = rest.split_once('/').unwrap_or((rest, ""));
    volume_base(id)?;
    Some((id, tail))
}

/// Chemin avec des « / », quel que soit le système.
pub fn slash(path: &Path) -> String {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Chemin utilisé par l'application pour un dossier réel : dans le partage si possible,
/// sinon à travers son disque.
pub fn virtual_path(root: &Path, abs: &Path) -> Option<String> {
    let full = std::fs::canonicalize(abs).ok()?;
    if let Ok(inside) = full.strip_prefix(root) {
        return Some(slash(inside));
    }
    let volume = volumes()
        .into_iter()
        .filter(|v| full.starts_with(&v.mount))
        .max_by_key(|v| v.mount.components().count())?;
    let rest = slash(full.strip_prefix(&volume.mount).ok()?);
    Some(if rest.is_empty() {
        format!("@{}", volume.id)
    } else {
        format!("@{}/{rest}", volume.id)
    })
}

/// Fichier caché : nom commençant par un point, ou attribut « caché »/« système » sous Windows.
pub fn is_hidden(name: &str, meta: &std::fs::Metadata) -> bool {
    if name.starts_with('.') {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const HIDDEN: u32 = 0x2;
        const SYSTEM: u32 = 0x4;
        if meta.file_attributes() & (HIDDEN | SYSTEM) != 0 {
            return true;
        }
    }
    let _ = meta;
    false
}

/// Bureau, Téléchargements… (l'emplacement réel est demandé au système).
fn quick_folders() -> Vec<(&'static str, &'static str, PathBuf)> {
    [
        ("desktop", "Bureau", dirs::desktop_dir()),
        ("downloads", "Téléchargements", dirs::download_dir()),
        ("documents", "Documents", dirs::document_dir()),
        ("pictures", "Images", dirs::picture_dir()),
        ("music", "Musique", dirs::audio_dir()),
        ("videos", "Vidéos", dirs::video_dir()),
    ]
    .into_iter()
    .filter_map(|(id, name, dir)| dir.filter(|d| d.is_dir()).map(|d| (id, name, d)))
    .collect()
}

/// Raccourcis et disques. Un invité ne voit que ce qui lui est accessible.
pub fn list_places(root: &Path, shared: &[String], for_guest: bool) -> Vec<Place> {
    let mut out = Vec::new();
    for (id, name, dir) in quick_folders() {
        let Some(path) = virtual_path(root, &dir) else {
            continue;
        };
        let allowed = match split_volume(&path) {
            Some((volume, _)) => shared.iter().any(|s| s == volume),
            None => true,
        };
        if for_guest && !allowed {
            continue;
        }
        out.push(Place {
            kind: "folder".into(),
            id: id.into(),
            name: name.into(),
            path,
            total: None,
            free: None,
            shared: allowed,
        });
    }
    for volume in volumes() {
        let is_shared = shared.iter().any(|s| *s == volume.id);
        if for_guest && !is_shared {
            continue;
        }
        out.push(Place {
            kind: "drive".into(),
            path: format!("@{}", volume.id),
            id: volume.id,
            name: volume.name,
            total: Some(volume.total),
            free: Some(volume.free),
            shared: is_shared,
        });
    }
    out
}
