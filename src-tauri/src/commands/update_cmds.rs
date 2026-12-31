use serde::Serialize;
use tauri::ipc::Channel;

/// Événements de progression du téléchargement, même forme que ceux du plugin updater.
#[derive(Clone, Serialize)]
#[serde(tag = "event", content = "data")]
pub enum UpdateEvent {
    #[serde(rename_all = "camelCase")]
    Started { content_length: Option<u64> },
    #[serde(rename_all = "camelCase")]
    Progress { chunk_length: usize },
    Finished,
}

/// Télécharge la mise à jour, vérifie sa signature minisign puis installe le paquet RPM.
///
/// Le plugin updater appelle `rpm -U` sans option, ce qui échoue sur Fedora 45 (RPM 6)
/// dont la politique par défaut exige une signature GPG (`_pkgverify_level all`).
/// Les paquets Tauri ne sont pas signés GPG : on ajoute donc `--nosignature`, l'authenticité
/// étant déjà garantie par la vérification minisign effectuée dans `update.download()`.
#[tauri::command]
pub async fn install_rpm_update(
    app: tauri::AppHandle,
    on_event: Channel<UpdateEvent>,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};

        use tauri_plugin_updater::UpdaterExt;

        let updater = app.updater().map_err(|e| e.to_string())?;
        let update = updater
            .check()
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Aucune mise à jour disponible".to_string())?;

        let mut started = false;
        let bytes = update
            .download(
                |chunk_length, content_length| {
                    if !started {
                        started = true;
                        let _ = on_event.send(UpdateEvent::Started { content_length });
                    }
                    let _ = on_event.send(UpdateEvent::Progress { chunk_length });
                },
                || {
                    let _ = on_event.send(UpdateEvent::Finished);
                },
            )
            .await
            .map_err(|e| e.to_string())?;

        let mut file = tempfile::Builder::new()
            .prefix("lan-explorer-update-")
            .suffix(".rpm")
            .tempfile()
            .map_err(|e| format!("Impossible de créer le fichier temporaire : {e}"))?;
        file.write_all(&bytes)
            .map_err(|e| format!("Impossible d'écrire le paquet : {e}"))?;
        file.flush()
            .map_err(|e| format!("Impossible d'écrire le paquet : {e}"))?;
        let path = file.path().to_path_buf();

        let rpm_args = ["rpm", "-U", "--replacepkgs", "--nosignature"];

        // 1. pkexec (boîte de dialogue Polkit de la session graphique)
        let pkexec_status = Command::new("pkexec")
            .args(rpm_args)
            .arg(&path)
            .status();
        if let Ok(status) = pkexec_status {
            if status.success() {
                return Ok(());
            }
            if status.code() == Some(126) {
                return Err("Installation annulée.".into());
            }
        }

        // 2. Repli : mot de passe demandé par zenity/kdialog puis sudo
        if let Ok(password) = ask_password_graphically() {
            let child = Command::new("sudo")
                .arg("-S")
                .args(rpm_args)
                .arg(&path)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();
            if let Ok(mut child) = child {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = writeln!(stdin, "{password}");
                }
                if let Ok(status) = child.wait() {
                    if status.success() {
                        return Ok(());
                    }
                }
            }
        }

        Err("L'installation du paquet a échoué (authentification refusée ou erreur rpm).".into())
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, on_event);
        Err("Installation RPM uniquement disponible sous Linux.".into())
    }
}

#[cfg(target_os = "linux")]
fn ask_password_graphically() -> Result<String, ()> {
    use std::process::Command;

    for (program, args) in [
        (
            "zenity",
            vec![
                "--password",
                "--title=Installation de la mise à jour",
                "--text=Mot de passe administrateur pour installer LAN Explorer :",
            ],
        ),
        (
            "kdialog",
            vec![
                "--password",
                "Mot de passe administrateur pour installer LAN Explorer :",
            ],
        ),
    ] {
        if let Ok(output) = Command::new(program).args(args).output() {
            if output.status.success() {
                return Ok(String::from_utf8_lossy(&output.stdout).trim().to_string());
            }
            return Err(());
        }
    }
    Err(())
}
