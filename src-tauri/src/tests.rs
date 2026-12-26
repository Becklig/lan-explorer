//! Tests automatiques : `cd src-tauri && cargo test`
use std::collections::HashSet;
use std::fs;
use std::io::{Seek, SeekFrom};
use std::path::PathBuf;

use crate::activity::Journal;
use crate::backup::engine::{self, Progress};
use crate::backup::repo::Repo;
use crate::backup::source::{ScanItem, Source};
use crate::backup::store::{valid_name, BlobStore, Kind, LocalBlobStore};
use crate::error::AppResult;
use crate::fs::metadata::to_secs;
use crate::fs::ops;
use crate::fs::transfer::read_full;
use crate::locking::LockManager;
use crate::network::permissions::to_host_path;
use crate::network::server::unique_name;
use crate::network::session::GuestInfo;
use crate::network::trust::{key_from_hex, to_hex};

/// Source de test : un dossier local.
struct LocalSource {
    root: PathBuf,
}

impl Source for LocalSource {
    fn scan(&self) -> AppResult<Vec<ScanItem>> {
        let mut out = Vec::new();
        let mut stack = vec![String::new()];
        while let Some(dir) = stack.pop() {
            let abs = if dir.is_empty() {
                self.root.clone()
            } else {
                self.root.join(&dir)
            };
            for entry in fs::read_dir(&abs)?.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let rel = if dir.is_empty() {
                    name.clone()
                } else {
                    format!("{dir}/{name}")
                };
                let meta = entry.metadata()?;
                let modified = meta.modified().ok().and_then(to_secs);
                if meta.is_dir() {
                    out.push(ScanItem {
                        path: rel.clone(),
                        is_dir: true,
                        size: 0,
                        modified,
                    });
                    stack.push(rel);
                } else {
                    out.push(ScanItem {
                        path: rel,
                        is_dir: false,
                        size: meta.len(),
                        modified,
                    });
                }
            }
        }
        Ok(out)
    }

    fn read_at(&self, path: &str, offset: u64, buf: &mut [u8]) -> AppResult<usize> {
        let mut file = fs::File::open(self.root.join(path))?;
        file.seek(SeekFrom::Start(offset))?;
        Ok(read_full(&mut file, buf)?)
    }
}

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
    let source = LocalSource { root: src.clone() };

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
    let source = LocalSource { root: src.clone() };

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
    let source = LocalSource { root: src };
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
    let source = LocalSource { root: src };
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
    // La corbeille est cachée : inaccessible aux invités.
    fs::create_dir_all(ops::trash_dir(&root)).unwrap();
    assert!(to_host_path(&root, "", ".corbeille-lan-explorer").is_err());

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
        delete: "ask".into(),
        since: 0,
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

#[test]
fn new_names_are_checked() {
    assert!(ops::valid_new_name("rapport.docx"));
    assert!(!ops::valid_new_name(""));
    assert!(!ops::valid_new_name("../x"));
    assert!(!ops::valid_new_name("a/b"));
    assert!(!ops::valid_new_name(".cache"));
    assert!(!ops::valid_new_name(" espace"));

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a.txt"), b"x").unwrap();

    let (rel, full) = ops::new_child(&root, "docs", "nouveau", true).unwrap();
    assert_eq!(rel, "docs/nouveau");
    assert!(full.ends_with("docs/nouveau"));
    assert!(ops::new_child(&root, "docs", "a.txt", true).is_err(), "existe déjà");
    assert!(ops::new_child(&root, "docs", "a.txt", false).is_ok());
    assert!(ops::new_child(&root, "docs", "../x", true).is_err());
}

#[test]
fn deleting_moves_to_the_trash() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/a.txt"), b"contenu").unwrap();
    let full = root.join("docs/a.txt");

    ops::move_to_trash(&root, &full, "docs/a.txt", "Alice").unwrap();

    assert!(!full.exists());
    let stamp = fs::read_dir(ops::trash_dir(&root))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read(stamp.join("a.txt")).unwrap(), b"contenu");
    assert!(fs::read_to_string(stamp.join("origine.txt")).unwrap().contains("Alice"));
}

#[test]
fn journal_remembers_who_did_what() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = Journal::new(tmp.path().join("activity.jsonl"));
    journal.record("Alice", "create", "docs/a.txt", false);
    journal.record("Bob", "modify", "docs/a.txt", false);
    journal.record("Bob", "mkdir", "autre", true);

    let events = journal.for_path("docs/a.txt", 10);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].actor, "Bob", "le plus récent d'abord");
    assert_eq!(events[1].actor, "Alice");
    assert_eq!(journal.recent(1)[0].path, "autre");
    assert!(journal.for_path("inconnu", 10).is_empty());
}

#[test]
fn locks_block_deletion_by_others() {
    let locks = LockManager::default();
    locks.lock("docs/a.txt", "Alice").unwrap();
    assert_eq!(locks.locked_by_other("docs", "Bob"), Some("Alice".to_string()));
    assert_eq!(locks.locked_by_other("docs", "Alice"), None);
    assert_eq!(locks.locked_by_other("doc", "Bob"), None);
    locks.remove_under("docs");
    assert!(locks.owner("docs/a.txt").is_none());
}

#[test]
fn unknown_drives_are_refused_to_guests() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    assert!(crate::fs::places::split_volume("docs/a.txt").is_none());
    assert!(crate::fs::places::split_volume("@inexistant/a").is_none());
    assert!(to_host_path(&root, "", "@inexistant/a").is_err());
}
