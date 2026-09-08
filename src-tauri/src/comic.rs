use std::cmp::Ordering;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tar::Archive as TarArchive;
use zip::ZipArchive;

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "webp"];

#[derive(Clone, Copy, Debug)]
enum ArchiveKind {
    Zip,
    Tar,
    Rar,
}

pub struct ComicSession {
    path: PathBuf,
    kind: ArchiveKind,
    /// Entry names inside the archive, sorted, images only.
    pages: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComicInfo {
    pub title: String,
    pub page_count: usize,
}

fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
}

fn is_image_entry(name: &str) -> bool {
    let path = Path::new(name);
    // skip macOS junk / hidden
    if name.contains("__MACOSX") || name.split('/').any(|p| p.starts_with('.')) {
        return false;
    }
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| IMAGE_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Case-insensitive natural order so page_2 comes before page_10.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let a = a.to_ascii_lowercase();
    let b = b.to_ascii_lowercase();
    let mut a_chars = a.chars().peekable();
    let mut b_chars = b.chars().peekable();

    loop {
        match (a_chars.peek().copied(), b_chars.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ac), Some(bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                let mut a_digits = String::new();
                while let Some(c) = a_chars.peek().copied() {
                    if c.is_ascii_digit() {
                        a_digits.push(c);
                        a_chars.next();
                    } else {
                        break;
                    }
                }
                let mut b_digits = String::new();
                while let Some(c) = b_chars.peek().copied() {
                    if c.is_ascii_digit() {
                        b_digits.push(c);
                        b_chars.next();
                    } else {
                        break;
                    }
                }

                let a_val: u128 = a_digits.parse().unwrap_or(0);
                let b_val: u128 = b_digits.parse().unwrap_or(0);
                match a_val.cmp(&b_val) {
                    Ordering::Equal => {
                        // Prefer shorter digit runs when values match (01 vs 001)
                        match a_digits.len().cmp(&b_digits.len()) {
                            Ordering::Equal => continue,
                            other => return other,
                        }
                    }
                    other => return other,
                }
            }
            (Some(ac), Some(bc)) => {
                a_chars.next();
                b_chars.next();
                match ac.cmp(&bc) {
                    Ordering::Equal => continue,
                    other => return other,
                }
            }
        }
    }
}

fn sort_pages(pages: &mut [String]) {
    pages.sort_by(|a, b| natural_cmp(a, b));
}

fn detect_kind(path: &Path) -> Result<ArchiveKind, String> {
    match extension_of(path).as_deref() {
        Some("cbz") | Some("zip") => Ok(ArchiveKind::Zip),
        Some("cbt") | Some("tar") => Ok(ArchiveKind::Tar),
        Some("cbr") | Some("rar") => Ok(ArchiveKind::Rar),
        other => Err(format!(
            "Unsupported format: {}. Use .cbr, .cbz, .cbt, or .pdf",
            other.unwrap_or("(none)")
        )),
    }
}

fn list_zip_pages(path: &Path) -> Result<Vec<String>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut pages = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        if !entry.is_dir() && is_image_entry(&name) {
            pages.push(name);
        }
    }
    sort_pages(&mut pages);
    Ok(pages)
}

fn list_tar_pages(path: &Path) -> Result<Vec<String>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = TarArchive::new(file);
    let mut pages = Vec::new();
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry
            .path()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .to_string();
        if entry.header().entry_type().is_file() && is_image_entry(&name) {
            pages.push(name);
        }
    }
    sort_pages(&mut pages);
    Ok(pages)
}

fn list_rar_pages(path: &Path) -> Result<Vec<String>, String> {
    let mut pages = Vec::new();
    let archive = unrar_ng::Archive::new(path)
        .open_for_listing()
        .map_err(|e| e.to_string())?;

    for result in archive {
        let header = result.map_err(|e| e.to_string())?;
        let name = header.filename.to_string_lossy().to_string();
        if !header.is_directory() && is_image_entry(&name) {
            pages.push(name);
        }
    }
    sort_pages(&mut pages);
    Ok(pages)
}

fn read_zip_page(path: &Path, entry_name: &str) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut entry = archive.by_name(entry_name).map_err(|e| e.to_string())?;
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn read_tar_page(path: &Path, entry_name: &str) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = TarArchive::new(file);
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let name = entry
            .path()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .to_string();
        if name == entry_name {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            return Ok(buf);
        }
    }
    Err(format!("Page not found in archive: {entry_name}"))
}

fn read_rar_page(path: &Path, entry_name: &str) -> Result<Vec<u8>, String> {
    let mut archive = unrar_ng::Archive::new(path)
        .open_for_processing()
        .map_err(|e| e.to_string())?;

    loop {
        let header = match archive.read_header() {
            Ok(Some(h)) => h,
            Ok(None) => break,
            Err(e) => return Err(e.to_string()),
        };
        let name = header.entry().filename.to_string_lossy().to_string();
        if name == entry_name {
            let (data, _rest) = header.read().map_err(|e| e.to_string())?;
            return Ok(data);
        }
        archive = header.skip().map_err(|e| e.to_string())?;
    }

    Err(format!("Page not found in archive: {entry_name}"))
}

pub fn open_path(path: PathBuf) -> Result<ComicSession, String> {
    if !path.is_file() {
        return Err("File not found".into());
    }
    let kind = detect_kind(&path)?;
    let pages = match kind {
        ArchiveKind::Zip => list_zip_pages(&path)?,
        ArchiveKind::Tar => list_tar_pages(&path)?,
        ArchiveKind::Rar => list_rar_pages(&path)?,
    };
    if pages.is_empty() {
        return Err("No images found in this comic archive".into());
    }
    Ok(ComicSession { path, kind, pages })
}

pub fn page_bytes(session: &ComicSession, index: usize) -> Result<Vec<u8>, String> {
    let entry = session
        .pages
        .get(index)
        .ok_or_else(|| format!("Page index out of range: {index}"))?;
    match session.kind {
        ArchiveKind::Zip => read_zip_page(&session.path, entry),
        ArchiveKind::Tar => read_tar_page(&session.path, entry),
        ArchiveKind::Rar => read_rar_page(&session.path, entry),
    }
}

pub fn info(session: &ComicSession) -> ComicInfo {
    let title = session
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Comic")
        .to_string();
    ComicInfo {
        title,
        page_count: session.pages.len(),
    }
}

pub type ComicState = Mutex<Option<ComicSession>>;
