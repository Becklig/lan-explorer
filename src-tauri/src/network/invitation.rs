use std::time::{Duration, Instant};

use uuid::Uuid;

use super::session::Invitation;

pub const INVITATION_TTL: Duration = Duration::from_secs(300);
pub const MAX_ATTEMPTS: u8 = 3;

/// PIN à 6 chiffres tiré de l'aléa du système (UUID v4).
pub fn generate_pin() -> String {
    format!("{:06}", Uuid::new_v4().as_u128() % 1_000_000)
}

/// `vault_mb` : quota du Coffre-fort de l'invité en Mo (0 = Coffre-fort désactivé).
pub fn new_invitation(scope: String, write: bool, remember: bool, vault_mb: u64) -> Invitation {
    Invitation {
        pin: generate_pin(),
        scope,
        write,
        remember,
        vault: vault_mb > 0,
        quota: vault_mb.saturating_mul(1024 * 1024),
        expires: Instant::now() + INVITATION_TTL,
        attempts_left: MAX_ATTEMPTS,
    }
}

/// Adresse IP locale utilisée pour sortir du PC (aucun paquet n'est envoyé).
pub fn local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

pub fn qr_svg(data: &str) -> Option<String> {
    let code = qrcode::QrCode::new(data.as_bytes()).ok()?;
    Some(
        code.render::<qrcode::render::svg::Color>()
            .min_dimensions(180, 180)
            .quiet_zone(true)
            .build(),
    )
}
