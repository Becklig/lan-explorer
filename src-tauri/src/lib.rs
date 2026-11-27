// Phase 1 : explorateur local (disque hôte), propriétés, verrouillage.
// Prévus pour la suite (vides pour l'instant) : network/, backup/, crypto/, cache/.
mod commands;
mod error;
mod fs;
mod locking;
mod state;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::fs_cmds::get_root,
            commands::fs_cmds::list_dir,
            commands::fs_cmds::lock_file,
            commands::fs_cmds::unlock_file,
            commands::properties_cmds::file_properties,
            commands::session_cmds::discover_sessions,
            commands::session_cmds::join_session,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de l'application Tauri");
}
