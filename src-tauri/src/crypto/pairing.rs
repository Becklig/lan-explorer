use spake2::{Ed25519Group, Identity, Password, Spake2};

use crate::error::{AppError, AppResult};

const ID_GUEST: &[u8] = b"lan-explorer guest";
const ID_HOST: &[u8] = b"lan-explorer host";

/// Échange de clés à mot de passe (SPAKE2) : le PIN à 6 chiffres ne circule jamais et ne peut
/// pas être retrouvé par force brute hors ligne en écoutant le réseau.
pub struct Pairing {
    state: Spake2<Ed25519Group>,
}

impl Pairing {
    pub fn start_guest(pin: &str) -> (Self, Vec<u8>) {
        let (state, msg) = Spake2::<Ed25519Group>::start_a(
            &Password::new(pin.as_bytes()),
            &Identity::new(ID_GUEST),
            &Identity::new(ID_HOST),
        );
        (Self { state }, msg)
    }

    pub fn start_host(pin: &str) -> (Self, Vec<u8>) {
        let (state, msg) = Spake2::<Ed25519Group>::start_b(
            &Password::new(pin.as_bytes()),
            &Identity::new(ID_GUEST),
            &Identity::new(ID_HOST),
        );
        (Self { state }, msg)
    }

    pub fn finish(self, peer_msg: &[u8]) -> AppResult<Vec<u8>> {
        self.state
            .finish(peer_msg)
            .map_err(|_| AppError::Net("échange de clés invalide".into()))
    }
}
