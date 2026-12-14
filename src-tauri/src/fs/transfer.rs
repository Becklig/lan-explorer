use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};
use crate::fs::metadata::to_secs;

/// Taille maximale d'un bloc échangé sur le réseau.
pub const MAX_CHUNK: usize = 256 * 1024;

/// Lit jusqu'à remplir `buf` (ou jusqu'à la fin du fichier). Renvoie le nombre d'octets lus.
pub fn read_full(file: &mut File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        let n = file.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}

/// Lit un bloc d'un fichier. Renvoie les octets lus et la taille totale du fichier.
pub fn read_chunk(path: &Path, offset: u64, len: usize) -> AppResult<(Vec<u8>, u64)> {
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    if meta.is_dir() {
        return Err(AppError::InvalidPath);
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut buf = vec![0u8; len.min(MAX_CHUNK)];
    let n = read_full(&mut file, &mut buf)?;
    buf.truncate(n);
    Ok((buf, meta.len()))
}

fn temp_path(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    target.with_file_name(format!(".{name}.lanexp-upload"))
}

/// Écrit un bloc dans un fichier temporaire ; au dernier bloc, le remplace atomiquement.
/// `base_modified` (date de modification vue par l'invité au téléchargement) protège contre
/// l'écrasement d'une version plus récente.
pub fn write_chunk(
    target: &Path,
    offset: u64,
    data: &[u8],
    last: bool,
    base_modified: Option<u64>,
) -> AppResult<()> {
    let tmp = temp_path(target);

    if offset == 0 {
        if let Some(base) = base_modified {
            let current = std::fs::metadata(target)?.modified().ok().and_then(to_secs);
            if current != Some(base) {
                return Err(AppError::Remote(
                    "Le fichier a été modifié sur l'hôte depuis votre téléchargement : envoi refusé"
                        .into(),
                ));
            }
        }
        std::fs::write(&tmp, data)?;
    } else {
        let mut file = OpenOptions::new().append(true).open(&tmp)?;
        if file.metadata()?.len() != offset {
            return Err(AppError::Net("envoi désordonné".into()));
        }
        file.write_all(data)?;
    }

    if last {
        if let Ok(meta) = std::fs::metadata(target) {
            let _ = std::fs::set_permissions(&tmp, meta.permissions());
        }
        std::fs::rename(&tmp, target)?;
    }
    Ok(())
}
