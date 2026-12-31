// Explorateur de fichiers collaboratif sur réseau local.
// Hôte / invités, canal chiffré (PIN + SPAKE2), permissions et suppression avec confirmation,
// journal d'activité, cache LRU, backups Parachute (blocs dédupliqués, compression, chiffrement).
mod activity;
mod backup;
mod cache;
mod commands;
mod config;
mod crypto;
mod error;
mod fs;
mod locking;
mod network;
mod state;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use tauri::Manager;

use network::server::HostCtx;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState::new())
        .setup(|app| {
            let state = app.state::<AppState>();
            let ctx = Arc::new(HostCtx {
                root: state.root.clone(),
                locks: state.locks.clone(),
                net: state.net.clone(),
                trust: state.trust.clone(),
                journal: state.journal.clone(),
                control: state.control.clone(),
                app: app.handle().clone(),
            });
            tauri::async_runtime::spawn(network::start_host(ctx));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::fs_cmds::get_root,
            commands::fs_cmds::list_dir,
            commands::fs_cmds::lock_file,
            commands::fs_cmds::unlock_file,
            commands::file_cmds::open_file,
            commands::file_cmds::send_changes,
            commands::file_cmds::cache_info,
            commands::file_cmds::set_cache_limit,
            commands::file_cmds::clear_cache,
            commands::properties_cmds::file_properties,
            commands::session_cmds::discover_sessions,
            commands::session_cmds::list_known,
            commands::session_cmds::join_session,
            commands::session_cmds::connect_known,
            commands::session_cmds::forget_host,
            commands::session_cmds::list_connected,
            commands::session_cmds::leave_session,
            commands::session_cmds::create_invitation,
            commands::session_cmds::cancel_invitation,
            commands::session_cmds::list_guests,
            commands::session_cmds::list_trusted,
            commands::session_cmds::revoke_device,
            commands::session_cmds::update_device,
            commands::session_cmds::kick_guest,
            commands::backup_cmds::list_backups,
            commands::backup_cmds::create_backup,
            commands::backup_cmds::run_backup,
            commands::backup_cmds::delete_backup,
            commands::backup_cmds::list_snapshots,
            commands::backup_cmds::restore_snapshot,
            commands::backup_cmds::delete_snapshot,
            commands::backup_cmds::backup_status,
            commands::backup_cmds::open_backup_folder,
            commands::settings_cmds::get_settings,
            commands::settings_cmds::save_settings,
            commands::settings_cmds::browse_folders,
            commands::ops_cmds::create_folder,
            commands::ops_cmds::create_file,
            commands::ops_cmds::delete_entry,
            commands::ops_cmds::upload_file,
            commands::ops_cmds::open_trash,
            commands::ops_cmds::list_pending_deletes,
            commands::ops_cmds::answer_delete,
            commands::ops_cmds::recent_activity,
            commands::places_cmds::list_places,
            commands::places_cmds::set_drive_shared,
            commands::update_cmds::install_rpm_update,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de l'application Tauri");
}
