//! Recursive library scan: skip hidden files, symlinks, and unreadable entries.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use walkdir::WalkDir;

use super::ops::path_to_rel;
use super::LibraryError;

/// Bytes hashed from each end of a comic file.
pub(crate) const FINGERPRINT_CHUNK: usize = 64 * 1024;

const COMIC_EXTS: &[&str] = &["cbz", "cbr", "cbt", "pdf", "zip", "rar", "tar"];

/// One comic discovered on disk. Fingerprint is filled later when needed.
#[derive(Debug, Clone)]
pub(crate) struct ScannedComic {
    pub rel_path: String,
    pub title: String,
    pub format: String,
    pub file_size: u64,
    pub modified_at: i64,
    pub abs_path: PathBuf,
}

/// Result of walking a library root.
#[derive(Debug, Default)]
pub(crate) struct ScanWalk {
    pub comics: Vec<ScannedComic>,
    pub skipped: usize,
}

/// True when `path` has a supported comic extension (case-insensitive).
#[must_use]
pub fn is_supported_comic(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            COMIC_EXTS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        })
}

/// Hash `file_size` plus the first and last 64 KiB of `path` with BLAKE3.
///
/// # Errors
///
/// Returns [`LibraryError`] if the file cannot be opened or read.
pub fn compute_fingerprint(path: &Path, file_size: u64) -> Result<String, LibraryError> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&file_size.to_le_bytes());

    let mut file = File::open(path)?;
    let mut buf = vec![0_u8; FINGERPRINT_CHUNK];
    let head = file.read(&mut buf)?;
    hasher.update(&buf[..head]);

    let chunk = u64::try_from(FINGERPRINT_CHUNK).unwrap_or(u64::MAX);
    if file_size > chunk {
        let tail_start = file_size.saturating_sub(chunk);
        file.seek(SeekFrom::Start(tail_start))?;
        let tail = file.read(&mut buf)?;
        hasher.update(&buf[..tail]);
    }

    Ok(hasher.finalize().to_hex().to_string())
}

pub(crate) fn scan_root(root: &Path) -> Result<ScanWalk, LibraryError> {
    if !root.is_dir() {
        return Err(LibraryError::NotFound(root.to_path_buf()));
    }

    let mut walk = ScanWalk::default();
    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| entry.depth() == 0 || !is_hidden_name(entry.file_name()));

    for result in walker {
        let Ok(entry) = result else {
            walk.skipped = walk.skipped.saturating_add(1);
            continue;
        };

        if entry.depth() == 0 {
            continue;
        }
        if entry.path_is_symlink() {
            continue;
        }
        if is_hidden_name(entry.file_name()) {
            continue;
        }
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();
        if !is_supported_comic(path) {
            continue;
        }

        match scanned_from_path(root, path) {
            Ok(comic) => walk.comics.push(comic),
            Err(_) => {
                walk.skipped = walk.skipped.saturating_add(1);
            }
        }
    }

    walk.comics.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(walk)
}

fn scanned_from_path(root: &Path, path: &Path) -> Result<ScannedComic, LibraryError> {
    let meta = std::fs::metadata(path)?;
    let file_size = meta.len();
    let modified_at = modified_millis(&meta)?;
    let rel_path = path_to_rel(root, path)?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Comic")
        .to_owned();
    let format = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    Ok(ScannedComic {
        rel_path,
        title,
        format,
        file_size,
        modified_at,
        abs_path: path.to_path_buf(),
    })
}

pub(crate) fn modified_millis(meta: &std::fs::Metadata) -> Result<i64, LibraryError> {
    let modified = meta.modified()?;
    let duration = modified
        .duration_since(UNIX_EPOCH)
        .map_err(|_| LibraryError::OutOfRange)?;
    i64::try_from(duration.as_millis()).map_err(|_| LibraryError::OutOfRange)
}

fn is_hidden_name(name: &std::ffi::OsStr) -> bool {
    name.to_str().is_some_and(|s| s.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("pelta-scan-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn fingerprint_changes_when_bytes_change() {
        let dir = temp_dir();
        let path = dir.join("a.cbz");
        fs::write(&path, b"hello-comic-bytes").expect("write");
        let first = compute_fingerprint(&path, 17).expect("fp1");
        fs::write(&path, b"hello-comic-bytez").expect("rewrite");
        let second = compute_fingerprint(&path, 17).expect("fp2");
        assert_ne!(first, second, "fingerprint must follow file bytes");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn supported_extensions_are_case_insensitive() {
        assert!(is_supported_comic(Path::new("A.CBZ")));
        assert!(is_supported_comic(Path::new("b.cbr")));
        assert!(is_supported_comic(Path::new("c.pdf")));
        assert!(is_supported_comic(Path::new("D.PDF")));
        assert!(!is_supported_comic(Path::new("d.txt")));
    }
}
