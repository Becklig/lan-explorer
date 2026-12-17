//! Dépôt de sauvegarde chiffré : blocs dédupliqués + snapshots.
//! Tout ce qui part vers le stockage est compressé (zstd) puis chiffré (ChaCha20-Poly1305).
use std::collections::HashSet;
use std::sync::Mutex;

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

use super::compress::{compress, decompress};
use super::snapshot::Snapshot;
use super::store::{BlobStore, Kind};
use crate::crypto::keys::random16;
use crate::error::{AppError, AppResult};

/// Trois clés distinctes dérivées de la clé maîtresse du dépôt.
struct Keys {
    id_key: [u8; 32],
    data_key: [u8; 32],
    snap_key: [u8; 32],
}

impl Keys {
    fn from_master(master: &[u8; 32]) -> Self {
        Self {
            id_key: blake3::derive_key("lan-explorer backup v1 chunk-id", master),
            data_key: blake3::derive_key("lan-explorer backup v1 chunk-data", master),
            snap_key: blake3::derive_key("lan-explorer backup v1 snapshot", master),
        }
    }
}

fn seal(key: &[u8; 32], nonce: &[u8], plain: &[u8]) -> AppResult<Vec<u8>> {
    ChaCha20Poly1305::new(Key::from_slice(key))
        .encrypt(Nonce::from_slice(nonce), plain)
        .map_err(|_| AppError::Net("chiffrement impossible".into()))
}

fn open(key: &[u8; 32], nonce: &[u8], data: &[u8]) -> AppResult<Vec<u8>> {
    ChaCha20Poly1305::new(Key::from_slice(key))
        .decrypt(Nonce::from_slice(nonce), data)
        .map_err(|_| AppError::Remote("Données illisibles : clé incorrecte ou dépôt altéré".into()))
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 || !text.is_ascii() {
        return None;
    }
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok())
        .collect()
}

pub struct Repo {
    store: Box<dyn BlobStore>,
    keys: Keys,
    /// Liste des blocs déjà présents, chargée une fois par sauvegarde (évite un aller-retour
    /// réseau par bloc avec un stockage distant).
    index: Mutex<Option<HashSet<String>>>,
}

impl Repo {
    pub fn new(store: Box<dyn BlobStore>, master: &[u8; 32]) -> Self {
        Self {
            store,
            keys: Keys::from_master(master),
            index: Mutex::new(None),
        }
    }

    pub fn load_index(&self) -> AppResult<()> {
        let names = self.store.list(Kind::Chunk)?;
        *self.index.lock().unwrap() = Some(names.into_iter().collect());
        Ok(())
    }

    pub fn has_chunk(&self, id: &str) -> bool {
        if let Some(set) = self.index.lock().unwrap().as_ref() {
            return set.contains(id);
        }
        self.store.has(Kind::Chunk, id).unwrap_or(false)
    }

    /// Stocke un bloc. L'identifiant est un hash à clé du contenu : deux blocs identiques ont le
    /// même identifiant (déduplication), mais sans la clé on ne peut pas tester si un fichier connu
    /// est présent. Renvoie l'identifiant et, si le bloc était nouveau, sa taille stockée.
    pub fn put_chunk(&self, plain: &[u8]) -> AppResult<(String, Option<u64>)> {
        let hash = blake3::keyed_hash(&self.keys.id_key, plain);
        let id = hash.to_hex().to_string();
        if self.has_chunk(&id) {
            return Ok((id, None));
        }
        // Le nonce est dérivé du contenu : même contenu, même chiffré ; contenus différents,
        // nonces différents.
        let sealed = seal(&self.keys.data_key, &hash.as_bytes()[..12], &compress(plain)?)?;
        self.store.put(Kind::Chunk, &id, &sealed)?;
        if let Some(set) = self.index.lock().unwrap().as_mut() {
            set.insert(id.clone());
        }
        Ok((id, Some(sealed.len() as u64)))
    }

    pub fn get_chunk(&self, id: &str) -> AppResult<Vec<u8>> {
        let data = self.store.get(Kind::Chunk, id)?;
        let nonce = hex_decode(&id[..24]).ok_or(AppError::InvalidPath)?;
        let plain = decompress(&open(&self.keys.data_key, &nonce, &data)?)?;
        let check = blake3::keyed_hash(&self.keys.id_key, &plain).to_hex();
        if check.as_str() != id {
            return Err(AppError::Remote("Bloc altéré dans le dépôt".into()));
        }
        Ok(plain)
    }

    pub fn put_snapshot(&self, snapshot: &Snapshot) -> AppResult<()> {
        let json = serde_json::to_vec(snapshot).map_err(|e| AppError::Net(e.to_string()))?;
        let random = random16();
        let nonce = &random[..12];
        let sealed = seal(&self.keys.snap_key, nonce, &compress(&json)?)?;
        let mut blob = nonce.to_vec();
        blob.extend_from_slice(&sealed);
        self.store.put(Kind::Snapshot, &snapshot.id, &blob)
    }

    pub fn get_snapshot(&self, id: &str) -> AppResult<Snapshot> {
        let blob = self.store.get(Kind::Snapshot, id)?;
        if blob.len() < 12 {
            return Err(AppError::Remote("Snapshot illisible".into()));
        }
        let (nonce, body) = blob.split_at(12);
        let json = decompress(&open(&self.keys.snap_key, nonce, body)?)?;
        serde_json::from_slice(&json).map_err(|e| AppError::Net(e.to_string()))
    }

    /// Tous les snapshots, du plus récent au plus ancien.
    pub fn list_snapshots(&self) -> AppResult<Vec<Snapshot>> {
        let mut out = Vec::new();
        for id in self.store.list(Kind::Snapshot)? {
            out.push(self.get_snapshot(&id)?);
        }
        out.sort_by(|a, b| b.created.cmp(&a.created));
        Ok(out)
    }

    pub fn delete_snapshot(&self, id: &str) -> AppResult<()> {
        self.store.delete(Kind::Snapshot, id)
    }

    /// Supprime les blocs qu'aucun snapshot ne référence plus. Renvoie leur nombre.
    pub fn prune(&self) -> AppResult<usize> {
        let mut used: HashSet<String> = HashSet::new();
        for snapshot in self.list_snapshots()? {
            for entry in snapshot.entries {
                used.extend(entry.chunks);
            }
        }
        let mut removed = 0;
        for id in self.store.list(Kind::Chunk)? {
            if !used.contains(&id) {
                self.store.delete(Kind::Chunk, &id)?;
                removed += 1;
            }
        }
        // L'index mémorisé n'est plus à jour.
        *self.index.lock().unwrap() = None;
        Ok(removed)
    }
}
