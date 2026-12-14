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
