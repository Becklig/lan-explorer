use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::network::trust::write_private;

/// Réglages mémorisés d'un lancement à l'autre. Pris en compte au prochain démarrage.
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Dossier partagé (« Disque Hôte »). Vide : dossier personnel.
    #[serde(default)]
    pub root: Option<String>,
    /// Nom affiché aux autres ordinateurs. Vide : nom de la machine.
    #[serde(default)]
    pub host_name: Option<String>,
    /// Disques visibles par les invités ayant accès à tout le disque hôte.
    #[serde(default)]
    pub shared_drives: Vec<String>,
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join("settings.json"))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        let json = serde_json::to_vec_pretty(self)?;
        write_private(&dir.join("settings.json"), &json)
    }
}
