use uuid::Uuid;

pub struct SessionKeys {
    pub client_to_host: [u8; 32],
    pub host_to_client: [u8; 32],
}

/// Dérive une clé par sens de communication à partir du secret partagé issu du PIN.
pub fn derive(shared_secret: &[u8]) -> SessionKeys {
    SessionKeys {
        client_to_host: blake3::derive_key("lan-explorer v1 client-to-host", shared_secret),
        host_to_client: blake3::derive_key("lan-explorer v1 host-to-client", shared_secret),
    }
}

/// Dérive les clés d'une reconnexion à partir de la clé mémorisée et de deux nonces frais.
pub fn derive_resume(key: &[u8; 32], nonce_guest: &[u8; 16], nonce_host: &[u8; 16]) -> SessionKeys {
    let mut material = Vec::with_capacity(64);
    material.extend_from_slice(key);
    material.extend_from_slice(nonce_guest);
    material.extend_from_slice(nonce_host);
    SessionKeys {
        client_to_host: blake3::derive_key("lan-explorer v1 resume client-to-host", &material),
        host_to_client: blake3::derive_key("lan-explorer v1 resume host-to-client", &material),
    }
}

/// 16 octets aléatoires (aléa du système, via UUID v4).
pub fn random16() -> [u8; 16] {
    *Uuid::new_v4().as_bytes()
}

/// 32 octets aléatoires pour une clé d'appareil.
pub fn random32() -> [u8; 32] {
    let mut out = [0u8; 32];
    out[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    out[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    out
}
