pub mod client;
pub mod control;
pub mod discovery;
pub mod invitation;
pub mod permissions;
pub mod protocol;
pub mod server;
pub mod session;
pub mod transport;
pub mod trust;

use std::sync::Arc;

use tokio::net::TcpListener;

use server::HostCtx;

/// Port TCP habituel (à ouvrir dans le pare-feu). Un port libre est choisi s'il est occupé.
pub const DEFAULT_PORT: u16 = 47474;

pub async fn start_host(ctx: Arc<HostCtx>) {
    let listener = match TcpListener::bind(("0.0.0.0", DEFAULT_PORT)).await {
        Ok(listener) => listener,
        Err(_) => match TcpListener::bind(("0.0.0.0", 0)).await {
            Ok(listener) => listener,
            Err(e) => {
                eprintln!("[réseau] impossible d'ouvrir un port : {e}");
                return;
            }
        },
    };
    let port = listener
        .local_addr()
        .map(|a| a.port())
        .unwrap_or(DEFAULT_PORT);
    ctx.net.set_port(port);

    match discovery::start(ctx.net.clone(), port) {
        Ok(daemon) => ctx.net.set_mdns(daemon),
        Err(e) => eprintln!("[mDNS] {e}"),
    }

    server::run(ctx, listener).await;
}
