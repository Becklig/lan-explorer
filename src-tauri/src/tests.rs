//! Tests automatiques : `cd src-tauri && cargo test`
use std::collections::HashSet;
use std::fs;

use crate::backup::engine::{self, Progress};
use crate::backup::repo::Repo;
use crate::backup::source::LocalSource;
use crate::backup::store::{valid_name, BlobStore, Kind, LocalBlobStore};
use crate::network::permissions::to_host_path;
use crate::network::server::unique_name;
use crate::network::session::GuestInfo;
use crate::network::trust::{key_from_hex, to_hex};

/// Octets pseudo-aléatoires reproductibles (pas de dépendance).
fn pseudo_random(len: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..len)
        .map(|_| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as u8
        })
        .collect()
}

fn new_repo(dir: &std::path::Path, key: u8) -> Repo {
    Repo::new(Box::new(LocalBlobStore::new(dir.to_path_buf())), &[key; 32])
}

#[test]
fn backup_then_restore_gives_identical_files() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    fs::create_dir_all(src.join("docs/deep")).unwrap();
    fs::write(src.join("a.txt"), b"bonjour").unwrap();
    fs::write(src.join("empty.bin"), b"").unwrap();
    let big = pseudo_random(3 * 1024 * 1024 + 123, 1);
    fs::write(src.join("docs/deep/big.bin"), &big).unwrap();
    fs::write(src.join("docs/copy.bin"), &big).unwrap(); // même contenu : dédupliqué

    let repo = new_repo(&tmp.path().join("repo"), 7);
    let source = LocalSource::new(src.clone(), vec![]);

    let first = engine::run(&repo, &source, "test", "", 10, &mut |_p: &Progress| {}).unwrap();
    assert_eq!(first.stats.files, 4);
    assert!(first.stats.reused_chunks > 0, "le fichier copié doit être dédupliqué");

    // Deuxième sauvegarde sans changement : rien de nouveau à stocker.
    let second = engine::run(&repo, &source, "test", "", 10, &mut |_p: &Progress| {}).unwrap();
    assert_eq!(second.stats.unchanged_files, 4);
    assert_eq!(second.stats.new_bytes, 0);
    assert_eq!(repo.list_snapshots().unwrap().len(), 2);

    // Restauration : les fichiers doivent être identiques à l'original.
    let dest = tmp.path().join("restore");
    fs::create_dir_all(&dest).unwrap();
    engine::restore(&repo, &second, &dest, None, &mut |_p: &Progress| {}).unwrap();
    for rel in ["a.txt", "empty.bin", "docs/deep/big.bin", "docs/copy.bin"] {
        assert_eq!(fs::read(src.join(rel)).unwrap(), fs::read(dest.join(rel)).unwrap(), "{rel}");
    }
}

#[test]
fn retention_keeps_only_the_latest_snapshots_and_prunes_chunks() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    fs::create_dir_all(&src).unwrap();
    let repo_dir = tmp.path().join("repo");
    let repo = new_repo(&repo_dir, 3);
    let source = LocalSource::new(src.clone(), vec![]);

    for i in 0..3u64 {
        // Taille différente à chaque tour, pour que le changement soit toujours détecté.
        fs::write(src.join("a.txt"), pseudo_random(200 * 1024 + i as usize, 10 + i)).unwrap();
        engine::run(&repo, &source, "t", "", 2, &mut |_p: &Progress| {}).unwrap();
    }

    let snapshots = repo.list_snapshots().unwrap();
    assert_eq!(snapshots.len(), 2);

    let mut used: HashSet<String> = HashSet::new();
    for snapshot in snapshots {
        for entry in snapshot.entries {
            used.extend(entry.chunks);
        }
    }
    let store = LocalBlobStore::new(repo_dir);
    assert_eq!(store.list(Kind::Chunk).unwrap().len(), used.len(), "blocs orphelins non supprimés");
}

#[test]
fn wrong_key_cannot_read_snapshots() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("secret.txt"), b"contenu confidentiel").unwrap();
    let repo_dir = tmp.path().join("repo");

    let repo = new_repo(&repo_dir, 1);
    let source = LocalSource::new(src, vec![]);
    engine::run(&repo, &source, "t", "", 5, &mut |_p: &Progress| {}).unwrap();

    let other = new_repo(&repo_dir, 2);
    assert!(other.list_snapshots().is_err());
}

#[test]
fn tampered_chunks_are_detected() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.bin"), pseudo_random(100 * 1024, 9)).unwrap();
    let repo_dir = tmp.path().join("repo");

    let repo = new_repo(&repo_dir, 4);
    let source = LocalSource::new(src, vec![]);
    engine::run(&repo, &source, "t", "", 5, &mut |_p: &Progress| {}).unwrap();

    let id = LocalBlobStore::new(repo_dir.clone())
        .list(Kind::Chunk)
        .unwrap()
        .remove(0);
    assert!(repo.get_chunk(&id).is_ok());

    let path = repo_dir.join("chunks").join(&id[..2]).join(&id);
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] ^= 0xff;
    fs::write(&path, bytes).unwrap();
    assert!(repo.get_chunk(&id).is_err());
}

#[test]
fn guests_cannot_escape_or_reach_hidden_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("public/docs")).unwrap();
    fs::create_dir_all(root.join(".secret")).unwrap();
    fs::write(root.join(".secret/key"), b"x").unwrap();
    fs::write(root.join("public/.hidden"), b"x").unwrap();

    assert_eq!(to_host_path(&root, "", "public/docs").unwrap(), "public/docs");
    assert_eq!(to_host_path(&root, "public", "docs").unwrap(), "public/docs");
    assert!(to_host_path(&root, "", "../etc").is_err());
    assert!(to_host_path(&root, "", ".secret").is_err());
    assert!(to_host_path(&root, "", ".secret/key").is_err());
    assert!(to_host_path(&root, "public", "../.secret").is_err());
    assert!(to_host_path(&root, "public", ".hidden").is_err());
    assert!(to_host_path(&root, "", "inexistant").is_err());

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join(".secret"), root.join("public/lien")).unwrap();
        assert!(to_host_path(&root, "", "public/lien").is_err());
        assert!(to_host_path(&root, "public", "lien").is_err());
    }
}

fn guest(name: &str) -> GuestInfo {
    GuestInfo {
        id: "1".into(),
        name: name.into(),
        scope: String::new(),
        write: true,
        address: "127.0.0.1:1".into(),
        device_id: None,
        vault: false,
        quota: 0,
    }
}

#[test]
fn guest_names_are_unique_and_cannot_impersonate_the_host() {
    assert_eq!(unique_name("Alice".into(), &[]), "Alice");
    assert_eq!(unique_name("Alice".into(), &[guest("Alice")]), "Alice (2)");
    assert_ne!(unique_name("Moi (hôte)".into(), &[]), "Moi (hôte)");
}

#[test]
fn keys_and_blob_names_are_validated() {
    let key = [0xabu8; 32];
    assert_eq!(key_from_hex(&to_hex(&key)).unwrap(), key);
    assert!(key_from_hex("zz").is_none());
    assert!(key_from_hex(&"g".repeat(64)).is_none());

    assert!(valid_name(Kind::Chunk, &"a".repeat(64)));
    assert!(!valid_name(Kind::Chunk, "../../etc/passwd"));
    assert!(!valid_name(Kind::Snapshot, &"A".repeat(32)));
}
