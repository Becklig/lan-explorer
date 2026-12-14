use std::path::Path;
use std::process::Command;

use crate::error::{AppError, AppResult};

/// Ouvre un fichier avec l'application par défaut du système.
pub fn open_with_system(path: &Path) -> AppResult<()> {
    #[cfg(target_os = "linux")]
    let mut cmd = Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    };

    let mut child = cmd
        .arg(path)
        .spawn()
        .map_err(|e| AppError::Net(format!("ouverture impossible : {e}")))?;
    // On attend la fin du lanceur en arrière-plan pour ne pas laisser de processus zombie.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
