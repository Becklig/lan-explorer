use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

use crate::error::{AppError, AppResult};

/// Chiffrement ChaCha20-Poly1305 à sens unique. Le nonce est un compteur : chaque sens de
/// communication a sa propre clé, donc un nonce n'est jamais réutilisé avec la même clé.
pub struct Cipher {
    inner: ChaCha20Poly1305,
    counter: u64,
}

impl Cipher {
    pub fn new(key: &[u8; 32]) -> Self {
        Self {
            inner: ChaCha20Poly1305::new(Key::from_slice(key)),
            counter: 0,
        }
    }

    fn next_nonce(&mut self) -> [u8; 12] {
        let mut nonce = [0u8; 12];
        nonce[4..].copy_from_slice(&self.counter.to_be_bytes());
        self.counter += 1;
        nonce
    }

    pub fn seal(&mut self, plaintext: &[u8]) -> AppResult<Vec<u8>> {
        let nonce = self.next_nonce();
        self.inner
            .encrypt(Nonce::from_slice(&nonce), plaintext)
            .map_err(|_| AppError::Net("chiffrement impossible".into()))
    }

    pub fn open(&mut self, ciphertext: &[u8]) -> AppResult<Vec<u8>> {
        let nonce = self.next_nonce();
        self.inner
            .decrypt(Nonce::from_slice(&nonce), ciphertext)
            .map_err(|_| AppError::Net("message illisible (clé ou PIN incorrect)".into()))
    }
}
