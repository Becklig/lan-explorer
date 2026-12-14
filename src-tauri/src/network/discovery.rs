use std::net::Ipv4Addr;
use std::sync::Arc;

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};

use super::session::{DiscoveredHost, NetState};

const SERVICE_TYPE: &str = "_lanexplorer._tcp.local.";

/// Annonce ce PC sur le réseau local et écoute les autres.
pub fn start(net: Arc<NetState>, port: u16) -> Result<ServiceDaemon, String> {
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;

    let short: String = net.host_id.chars().take(8).collect();
    let instance = format!("lanexplorer-{short}");
    let host = format!("{instance}.local.");
    let props = [("id", net.host_id.as_str()), ("name", net.host_name.as_str())];

    let info = ServiceInfo::new(SERVICE_TYPE, &instance, &host, "", port, &props[..])
        .map_err(|e| e.to_string())?
        .enable_addr_auto();
    daemon.register(info).map_err(|e| e.to_string())?;

    let receiver = daemon.browse(SERVICE_TYPE).map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        while let Ok(event) = receiver.recv() {
            match event {
                ServiceEvent::ServiceResolved(info) => {
                    let Some(id) = info.get_property_val_str("id") else {
                        continue;
                    };
                    let name = info
                        .get_property_val_str("name")
                        .unwrap_or("Inconnu")
                        .to_string();
                    let ip = info
                        .get_addresses()
                        .iter()
                        .filter_map(|a| a.to_string().parse::<Ipv4Addr>().ok())
                        .next();
                    let Some(ip) = ip else { continue };
                    net.set_discovered(
                        info.get_fullname().to_string(),
                        DiscoveredHost {
                            id: id.to_string(),
                            name,
                            address: format!("{}:{}", ip, info.get_port()),
                        },
                    );
                }
                ServiceEvent::ServiceRemoved(_, fullname) => net.remove_discovered(&fullname),
                _ => {}
            }
        }
    });

    Ok(daemon)
}
