// Phase 1 : explorateur local, propriétés, verrouillage.
// Phase 2 : réseau LAN (mDNS, invitation par PIN, canal chiffré, permissions).
// À venir : cache LRU et ouverture de fichiers, backup (fastcdc + zstd), QUIC.
mod commands;
mod crypto;
mod error;
mod fs;
mod locking;
mod network;
mod state;

use std::sync::Arc;

use tauri::Manager;

use network::server::HostCtx;
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            let state = app.state::<AppState>();
            let ctx = Arc::new(HostCtx {
                root: state.root.clone(),
                locks: state.locks.clone(),
                net: state.net.clone(),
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
            commands::properties_cmds::file_properties,
            commands::session_cmds::discover_sessions,
            commands::session_cmds::join_session,
            commands::session_cmds::list_connected,
            commands::session_cmds::leave_session,
            commands::session_cmds::create_invitation,
            commands::session_cmds::cancel_invitation,
            commands::session_cmds::list_guests,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de l'application Tauri");
}
