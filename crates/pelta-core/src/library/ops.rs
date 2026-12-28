//! Safe library file operations: copy-in, create folder, move, Trash.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::scanner::is_supported_comic;
use super::LibraryError;

/// Copy supported comic files into `root_dir/target_rel_folder`.
///
/// Sources are never modified. Name collisions become `name (2).cbz`, and so on.
///
/// # Errors
///
/// Returns [`LibraryError`] if the target escapes `root_dir`, a source is
/// missing, or a copy fails.
pub fn add_files(
    root_dir: &Path,
    target_rel_folder: &str,
    sources: &[PathBuf],
) -> Result<Vec<PathBuf>, LibraryError> {
    let target_rel = normalize_rel_path(target_rel_folder)?;
    let target_dir = resolve_under_root(root_dir, &target_rel)?;
    if !target_dir.is_dir() {
        return Err(LibraryError::NotFound(target_dir));
    }

    let mut copied = Vec::with_capacity(sources.len());
    for source in sources {
        if !source.is_file() {
            return Err(LibraryError::NotFound(source.clone()));
        }
        if !is_supported_comic(source) {
            return Err(LibraryError::InvalidName(format!(
                "unsupported comic file: {}",
                source.display()
            )));
        }
        let file_name = source
            .file_name()
            .ok_or_else(|| LibraryError::InvalidName(source.display().to_string()))?;
        let dest = unique_dest_path(&target_dir, file_name)?;
        fs::copy(source, &dest)?;
        copied.push(dest);
    }
    Ok(copied)
}

/// Create `name` under `parent_rel_folder` inside `root_dir`.
///
/// # Errors
///
/// Returns [`LibraryError`] if `name` is empty or contains `..`, `/`, or `\`,
/// or if the parent path escapes `root_dir`.
pub fn create_folder(
    root_dir: &Path,
    parent_rel_folder: &str,
    name: &str,
) -> Result<PathBuf, LibraryError> {
    validate_folder_name(name)?;
    let parent_rel = normalize_rel_path(parent_rel_folder)?;
    let parent = resolve_under_root(root_dir, &parent_rel)?;
    if !parent.is_dir() {
        return Err(LibraryError::NotFound(parent));
    }
    let dest = parent.join(name);
    ensure_inside_root(root_dir, &dest)?;
    fs::create_dir(&dest)?;
    Ok(dest)
}

/// Move `src_rel_path` into `dst_rel_folder`. Returns `(new_rel_path, dest_abs)`.
pub(crate) fn move_path(
    root_dir: &Path,
    src_rel_path: &str,
    dst_rel_folder: &str,
) -> Result<(String, PathBuf), LibraryError> {
    let src_rel = normalize_rel_path(src_rel_path)?;
    if src_rel.is_empty() {
        return Err(LibraryError::InvalidName(
            "cannot move the library root".to_owned(),
        ));
    }
    let dst_rel = normalize_rel_path(dst_rel_folder)?;
    if dst_rel == src_rel || dst_rel.starts_with(&format!("{src_rel}/")) {
        return Err(LibraryError::InvalidName(
            "cannot move a folder into itself".to_owned(),
        ));
    }

    let src = resolve_under_root(root_dir, &src_rel)?;
    if !src.exists() {
        return Err(LibraryError::NotFound(src));
    }
    let dst_dir = resolve_under_root(root_dir, &dst_rel)?;
    if !dst_dir.is_dir() {
        return Err(LibraryError::NotFound(dst_dir));
    }

    let file_name = src
        .file_name()
        .ok_or_else(|| LibraryError::InvalidName(src_rel.clone()))?;
    let dest = if src.is_file() {
        unique_dest_path(&dst_dir, file_name)?
    } else {
        let candidate = dst_dir.join(file_name);
        if candidate.exists() {
            return Err(LibraryError::InvalidName(format!(
                "destination already exists: {}",
                candidate.display()
            )));
        }
        candidate
    };
    ensure_inside_root(root_dir, &dest)?;
    fs::rename(&src, &dest)?;
    let new_rel = path_to_rel(root_dir, &dest)?;
    Ok((new_rel, dest))
}

/// Rename a comic file's stem in place while strictly preserving its extension.
///
/// Returns `(new_rel_path, dest_abs)`.
pub(crate) fn rename_comic_file(
    root_dir: &Path,
    src_rel_path: &str,
    new_title: &str,
) -> Result<(String, PathBuf), LibraryError> {
    let src_rel = normalize_rel_path(src_rel_path)?;
    if src_rel.is_empty() {
        return Err(LibraryError::InvalidName(
            "cannot rename the library root".to_owned(),
        ));
    }
    let src = resolve_under_root(root_dir, &src_rel)?;
    if !src.is_file() {
        return Err(LibraryError::NotFound(src));
    }
    let parent = src
        .parent()
        .ok_or_else(|| LibraryError::InvalidName(src_rel.clone()))?;
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| !e.is_empty());

    let mut clean = new_title.trim();
    if let Some(ext_str) = ext {
        let suffix = format!(".{ext_str}");
        if clean.len() > suffix.len()
            && clean[clean.len() - suffix.len()..].eq_ignore_ascii_case(&suffix)
        {
            clean = clean[..clean.len() - suffix.len()].trim();
        }
    }
    validate_folder_name(clean)?;

    let new_file_name = match ext {
        Some(ext_str) => format!("{clean}.{ext_str}"),
        None => clean.to_owned(),
    };
    let candidate = parent.join(&new_file_name);
    ensure_inside_root(root_dir, &candidate)?;
    if candidate == src {
        return Ok((src_rel, src));
    }
    if is_case_only_rename(&src, &candidate) && rename_case_only(&src, &candidate)? {
        let new_rel = path_to_rel(root_dir, &candidate)?;
        return Ok((new_rel, candidate));
    }
    let dest = unique_dest_path(parent, std::ffi::OsStr::new(&new_file_name))?;
    fs::rename(&src, &dest)?;
    let new_rel = path_to_rel(root_dir, &dest)?;
    Ok((new_rel, dest))
}

/// Rename a folder in place, rejecting collisions with any existing file or folder.
///
/// Returns `(new_rel_path, dest_abs)`.
pub(crate) fn rename_folder_dir(
    root_dir: &Path,
    src_rel_path: &str,
    new_name: &str,
) -> Result<(String, PathBuf), LibraryError> {
    let src_rel = normalize_rel_path(src_rel_path)?;
    if src_rel.is_empty() {
        return Err(LibraryError::InvalidName(
            "cannot rename the library root".to_owned(),
        ));
    }
    let clean = new_name.trim();
    validate_folder_name(clean)?;

    let src = resolve_under_root(root_dir, &src_rel)?;
    if !src.is_dir() {
        return Err(LibraryError::NotFound(src));
    }
    let parent = src
        .parent()
        .ok_or_else(|| LibraryError::InvalidName(src_rel.clone()))?;
    let dest = parent.join(clean);
    ensure_inside_root(root_dir, &dest)?;
    if dest == src {
        return Ok((src_rel, src));
    }
    if is_case_only_rename(&src, &dest) && rename_case_only(&src, &dest)? {
        let new_rel = path_to_rel(root_dir, &dest)?;
        return Ok((new_rel, dest));
    }
    if dest.exists() {
        return Err(LibraryError::InvalidName(format!(
            "destination already exists: {}",
            dest.display()
        )));
    }
    fs::rename(&src, &dest)?;
    let new_rel = path_to_rel(root_dir, &dest)?;
    Ok((new_rel, dest))
}

/// Send `rel_path` to the system Trash. Never falls back to unlinking.
///
/// On Android there is no freedesktop Trash, so the path is deleted in place
/// after confirming it stays strictly inside `root_dir`.
///
/// # Errors
///
/// Returns [`LibraryError::TrashFailed`] when the platform Trash rejects the
/// delete. The original path is left in place. On Android, returns
/// [`LibraryError`] on path traversal or filesystem failure.
pub fn remove_item(root_dir: &Path, rel_path: &str) -> Result<(), LibraryError> {
    let rel = normalize_rel_path(rel_path)?;
    if rel.is_empty() {
        return Err(LibraryError::InvalidName(
            "cannot trash the library root".to_owned(),
        ));
    }
    let full = resolve_under_root(root_dir, &rel)?;
    if !full.exists() {
        return Err(LibraryError::NotFound(full));
    }
    delete_library_path(root_dir, &full)
}

#[cfg(not(target_os = "android"))]
fn delete_library_path(_root_dir: &Path, full: &Path) -> Result<(), LibraryError> {
    trash::delete(full).map_err(|err| LibraryError::TrashFailed(err.to_string()))?;
    Ok(())
}

#[cfg(target_os = "android")]
fn delete_library_path(root_dir: &Path, full: &Path) -> Result<(), LibraryError> {
    ensure_inside_root(root_dir, full)?;
    let root = root_dir.canonicalize()?;
    let canon = full.canonicalize()?;
    if canon == root || !canon.starts_with(&root) {
        return Err(LibraryError::PathTraversal(full.display().to_string()));
    }
    if canon.is_dir() {
        fs::remove_dir_all(&canon)?;
    } else {
        fs::remove_file(&canon)?;
    }
    Ok(())
}

pub(crate) fn normalize_rel_path(rel: &str) -> Result<String, LibraryError> {
    let raw = rel.trim();
    if raw.contains('\0') {
        return Err(LibraryError::PathTraversal(rel.to_owned()));
    }
    if Path::new(raw).is_absolute() || raw.starts_with('/') || raw.starts_with('\\') {
        return Err(LibraryError::PathTraversal(rel.to_owned()));
    }
    let trimmed = raw.trim_matches(['/', '\\']);
    if trimmed.is_empty() || trimmed == "." {
        return Ok(String::new());
    }
    let path = Path::new(trimmed);
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let text = part.to_string_lossy();
                if text == ".." || text.contains('/') || text.contains('\\') {
                    return Err(LibraryError::PathTraversal(rel.to_owned()));
                }
                parts.push(text.into_owned());
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(LibraryError::PathTraversal(rel.to_owned()));
            }
        }
    }
    Ok(parts.join("/"))
}

pub(crate) fn resolve_under_root(root_dir: &Path, rel: &str) -> Result<PathBuf, LibraryError> {
    let normalized = normalize_rel_path(rel)?;
    let joined = if normalized.is_empty() {
        root_dir.to_path_buf()
    } else {
        let mut path = root_dir.to_path_buf();
        for part in normalized.split('/') {
            path.push(part);
        }
        path
    };
    ensure_inside_root(root_dir, &joined)?;
    Ok(joined)
}

pub(crate) fn path_to_rel(root_dir: &Path, path: &Path) -> Result<String, LibraryError> {
    let rel = path
        .strip_prefix(root_dir)
        .map_err(|_| LibraryError::PathTraversal(path.display().to_string()))?;
    let mut parts = Vec::new();
    for component in rel.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => {
                return Err(LibraryError::PathTraversal(path.display().to_string()));
            }
        }
    }
    Ok(parts.join("/"))
}

fn ensure_inside_root(root_dir: &Path, candidate: &Path) -> Result<(), LibraryError> {
    let root = if root_dir.exists() {
        root_dir.canonicalize()?
    } else {
        root_dir.to_path_buf()
    };

    if candidate.exists() {
        let canon = candidate.canonicalize()?;
        if !canon.starts_with(&root) {
            return Err(LibraryError::PathTraversal(candidate.display().to_string()));
        }
        return Ok(());
    }

    let mut current = candidate.to_path_buf();
    loop {
        if current.exists() {
            let canon = current.canonicalize()?;
            if !canon.starts_with(&root) {
                return Err(LibraryError::PathTraversal(candidate.display().to_string()));
            }
            return Ok(());
        }
        if !current.pop() {
            break;
        }
    }
    Err(LibraryError::PathTraversal(candidate.display().to_string()))
}

/// Reserved Windows DOS device names (case-insensitive, with or without extension).
const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn validate_folder_name(name: &str) -> Result<(), LibraryError> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.ends_with('.')
        || trimmed.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*')
        })
    {
        return Err(LibraryError::InvalidName(name.to_owned()));
    }
    let stem = trimmed.split('.').next().unwrap_or(trimmed);
    if WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
    {
        return Err(LibraryError::InvalidName(name.to_owned()));
    }
    Ok(())
}

fn is_case_only_rename(src: &Path, dest: &Path) -> bool {
    if src.parent() != dest.parent() {
        return false;
    }
    let (Some(src_name), Some(dest_name)) = (src.file_name(), dest.file_name()) else {
        return false;
    };
    if src_name == dest_name {
        return false;
    }
    src_name.to_string_lossy().to_lowercase() == dest_name.to_string_lossy().to_lowercase()
}

/// Safely perform a case-only rename on both case-insensitive (Windows/macOS) and
/// case-sensitive (Linux) filesystems.
///
/// Returns `Ok(true)` if the rename completed, or `Ok(false)` if `dest` is a
/// distinct existing entry on a case-sensitive filesystem (leaving `src` intact).
fn rename_case_only(src: &Path, dest: &Path) -> Result<bool, LibraryError> {
    if !dest.exists() {
        fs::rename(src, dest)?;
        return Ok(true);
    }
    let parent = src
        .parent()
        .ok_or_else(|| LibraryError::InvalidName(src.display().to_string()))?;
    let mut temp = None;
    for attempt in 0_u32..1_000 {
        let candidate = parent.join(format!(
            ".pelta-rename-{}-{attempt}",
            std::process::id()
        ));
        if !candidate.exists() {
            temp = Some(candidate);
            break;
        }
    }
    let temp = temp.ok_or_else(|| LibraryError::InvalidName("rename temp collision".to_owned()))?;
    fs::rename(src, &temp)?;
    if dest.exists() {
        // Distinct entry still exists on a case-sensitive filesystem; roll back.
        let _ = fs::rename(&temp, src);
        return Ok(false);
    }
    if let Err(err) = fs::rename(&temp, dest) {
        let _ = fs::rename(&temp, src);
        return Err(err.into());
    }
    Ok(true)
}

fn unique_dest_path(dir: &Path, file_name: &std::ffi::OsStr) -> Result<PathBuf, LibraryError> {
    let candidate = dir.join(file_name);
    if !candidate.exists() {
        return Ok(candidate);
    }
    let name = Path::new(file_name);
    let stem = name
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| LibraryError::InvalidName(file_name.to_string_lossy().into_owned()))?;
    let ext = name.extension().and_then(|s| s.to_str());
    for n in 2..10_000 {
        let renamed = match ext {
            Some(ext) => format!("{stem} ({n}).{ext}"),
            None => format!("{stem} ({n})"),
        };
        let path = dir.join(renamed);
        if !path.exists() {
            return Ok(path);
        }
    }
    Err(LibraryError::InvalidName(
        "too many filename collisions".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("pelta-ops-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn rejects_parent_and_absolute_paths() {
        let err = normalize_rel_path("../secret").unwrap_err();
        assert!(matches!(err, LibraryError::PathTraversal(_)), "{err}");
        let err = normalize_rel_path("/etc/passwd").unwrap_err();
        assert!(matches!(err, LibraryError::PathTraversal(_)), "{err}");
        let err = create_folder(Path::new("/tmp"), "", "..").unwrap_err();
        assert!(matches!(err, LibraryError::InvalidName(_)), "{err}");
        let err = create_folder(Path::new("/tmp"), "", "a/b").unwrap_err();
        assert!(matches!(err, LibraryError::InvalidName(_)), "{err}");
    }

    #[test]
    fn collision_rename_uses_numbered_suffix() {
        let dir = temp_dir();
        fs::write(dir.join("book.cbz"), b"one").expect("write");
        let dest = unique_dest_path(&dir, std::ffi::OsStr::new("book.cbz")).expect("unique");
        assert_eq!(
            dest.file_name().and_then(|s| s.to_str()),
            Some("book (2).cbz")
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_windows_illegal_and_reserved_names() {
        for bad in [
            "Batman: Year One",
            "a<b>c",
            "file?.cbz",
            "pipe|name",
            "star*",
            "quote\"",
            "trailing.",
            "CON",
            "nul",
            "Com1",
            "LPT9.txt",
        ] {
            let err = validate_folder_name(bad).unwrap_err();
            assert!(
                matches!(err, LibraryError::InvalidName(_)),
                "expected InvalidName for {bad:?}, got {err}"
            );
        }
        validate_folder_name("Batman - Year One").expect("valid name");
    }

    #[test]
    fn case_only_rename_changes_casing_without_collision_suffix() {
        let dir = temp_dir();
        fs::write(dir.join("batman.cbz"), b"one").expect("write");
        let (rel, dest) = rename_comic_file(&dir, "batman.cbz", "Batman").expect("rename file");
        assert_eq!(rel, "Batman.cbz");
        assert!(dest.is_file(), "renamed file should exist");

        fs::create_dir(dir.join("marvel")).expect("mkdir");
        let (folder_rel, folder_dest) =
            rename_folder_dir(&dir, "marvel", "Marvel").expect("rename folder");
        assert_eq!(folder_rel, "Marvel");
        assert!(folder_dest.is_dir(), "renamed folder should exist");

        let _ = fs::remove_dir_all(&dir);
    }
}
