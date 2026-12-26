use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use super::file_cmds::cache_root;
use super::fs_cmds::remote_call;
use crate::activity::{ActivityEvent, Journal};
use crate::cache::lru;
use crate::error::{AppError, AppResult};
use crate::fs::browser;
use crate::fs::metadata::{kind_of, to_secs};
use crate::locking::LockManager;
use crate::network::protocol::{Request, Response};
use crate::state::AppState;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Properties {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub is_dir: bool,
    pub size: u64,
    pub created: Option<u64>,
    pub modified: Option<u64>,
    pub readonly: bool,
    pub hidden: bool,
    pub locked_by: Option<String>,
    /// Renseigné côté invité : une copie à jour est présente dans le cache local.
    #[serde(default)]
    pub cached: bool,
    /// Qui a créé l'élément (si l'action est passée par LAN Explorer).
    #[serde(default)]
    pub created_by: Option<String>,
    /// Qui a modifié l'élément en dernier (si l'action est passée par LAN Explorer).
    #[serde(default)]
    pub modified_by: Option<String>,
    /// Dernières actions enregistrées sur cet élément, de la plus récente à la plus ancienne.
    #[serde(default)]
    pub history: Vec<ActivityEvent>,
}

/// Propriétés d'un élément du disque local (utilisée aussi par le serveur pour les invités).
pub fn collect(
    root: &Path,
    locks: &LockManager,
    journal: &Journal,
    path: &str,
) -> AppResult<Properties> {
    let full = browser::resolve(root, path)?;
    let meta = std::fs::metadata(&full)?;

    let name = if path.is_empty() {
        "Disque Hôte".to_string()
    } else if let Some((id, "")) = crate::fs::places::split_volume(path) {
        crate::fs::places::volume_name(id)
    } else {
        full.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string())
    };
    let is_dir = meta.is_dir();
    let modified = meta.modified().ok().and_then(to_secs);

    let history = journal.for_path(path, 10);
    let created_by = history
        .iter()
        .find(|e| e.action == "create" || e.action == "mkdir")
        .map(|e| e.actor.clone());
    // L'auteur de la dernière modification n'est affiché que si le journal est cohérent avec la
    // date réelle (sinon l'élément a été modifié depuis par un autre programme).
    let modified_by = history
        .iter()
        .find(|e| matches!(e.action.as_str(), "modify" | "create" | "mkdir"))
        .filter(|e| modified.map_or(true, |m| e.time + 5 >= m))
        .map(|e| e.actor.clone());

    Ok(Properties {
        hidden: name.starts_with('.'),
        kind: kind_of(&name, is_dir),
        locked_by: locks.owner(path),
        size: if is_dir { 0 } else { meta.len() },
        created: meta.created().ok().and_then(to_secs),
        modified,
        readonly: meta.permissions().readonly(),
        cached: false,
        created_by,
        modified_by,
        history,
        name,
        path: path.to_string(),
        is_dir,
    })
}

#[tauri::command]
pub async fn file_properties(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    session: Option<String>,
) -> AppResult<Properties> {
    if let Some(id) = session {
        let mut props = match remote_call(&state, &id, Request::Properties { path: path.clone() }).await? {
            Response::Props { props } => props,
            _ => return Err(AppError::Remote("Réponse inattendue de l'hôte".into())),
        };
        if let (Ok(root), Some(remote)) = (cache_root(&app), state.net.get_remote(&id)) {
            let entry = lru::entry_dir(&root, &remote.name, &path);
            props.cached = !props.is_dir
                && lru::is_fresh(
                    &entry,
                    &lru::file_name_of(&path),
                    props.modified.unwrap_or(0),
                    props.size,
                );
        }
        return Ok(props);
    }
    collect(&state.root, &state.locks, &state.journal, &path)
}
