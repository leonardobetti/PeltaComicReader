//! Archive extraction: open CBR/CBZ/CBT, list pages, extract bytes.

use crate::downscale::maybe_downscale_page;
use std::cmp::Ordering;
use std::collections::HashMap;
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

#[derive(Clone)]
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

#[derive(Debug, Serialize)]
pub struct PageBytes {
    pub index: usize,
    pub bytes: Vec<u8>,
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

fn read_zip_pages(path: &Path, wanted: &[(usize, String)]) -> Result<Vec<PageBytes>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(wanted.len());
    for (index, entry_name) in wanted {
        let mut entry = archive.by_name(entry_name).map_err(|e| e.to_string())?;
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        out.push(PageBytes {
            index: *index,
            bytes: buf,
        });
    }
    Ok(out)
}

fn read_tar_pages(path: &Path, wanted: &[(usize, String)]) -> Result<Vec<PageBytes>, String> {
    let mut remaining: HashMap<&str, usize> = wanted
        .iter()
        .map(|(index, name)| (name.as_str(), *index))
        .collect();
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut archive = TarArchive::new(file);
    let mut out = Vec::with_capacity(wanted.len());
    for entry in archive.entries().map_err(|e| e.to_string())? {
        if remaining.is_empty() {
            break;
        }
        let mut entry = entry.map_err(|e| e.to_string())?;
        let name = entry
            .path()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .to_string();
        if let Some(&index) = remaining.get(name.as_str()) {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            out.push(PageBytes { index, bytes: buf });
            remaining.remove(name.as_str());
        }
    }
    if !remaining.is_empty() {
        let missing = remaining.keys().next().copied().unwrap_or("?");
        return Err(format!("Page not found in archive: {missing}"));
    }
    Ok(out)
}

fn read_rar_pages(path: &Path, wanted: &[(usize, String)]) -> Result<Vec<PageBytes>, String> {
    let mut remaining: HashMap<String, usize> = wanted
        .iter()
        .map(|(index, name)| (name.clone(), *index))
        .collect();
    let mut archive = unrar_ng::Archive::new(path)
        .open_for_processing()
        .map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(wanted.len());

    loop {
        if remaining.is_empty() {
            break;
        }
        let header = match archive.read_header() {
            Ok(Some(h)) => h,
            Ok(None) => break,
            Err(e) => return Err(e.to_string()),
        };
        let name = header.entry().filename.to_string_lossy().to_string();
        if let Some(&index) = remaining.get(&name) {
            let (data, rest) = header.read().map_err(|e| e.to_string())?;
            out.push(PageBytes { index, bytes: data });
            remaining.remove(&name);
            archive = rest;
        } else {
            archive = header.skip().map_err(|e| e.to_string())?;
        }
    }

    if !remaining.is_empty() {
        let missing = remaining.keys().next().cloned().unwrap_or_default();
        return Err(format!("Page not found in archive: {missing}"));
    }
    Ok(out)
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
    let mut pages = pages_bytes(session, &[index])?;
    pages
        .pop()
        .map(|page| page.bytes)
        .ok_or_else(|| format!("Page index out of range: {index}"))
}

pub fn pages_bytes(session: &ComicSession, indices: &[usize]) -> Result<Vec<PageBytes>, String> {
    if indices.is_empty() {
        return Ok(Vec::new());
    }
    let mut wanted = Vec::with_capacity(indices.len());
    let mut seen = HashMap::new();
    for &index in indices {
        if seen.contains_key(&index) {
            continue;
        }
        let entry = session
            .pages
            .get(index)
            .ok_or_else(|| format!("Page index out of range: {index}"))?;
        seen.insert(index, ());
        wanted.push((index, entry.clone()));
    }
    let mut pages = match session.kind {
        ArchiveKind::Zip => read_zip_pages(&session.path, &wanted)?,
        ArchiveKind::Tar => read_tar_pages(&session.path, &wanted)?,
        ArchiveKind::Rar => read_rar_pages(&session.path, &wanted)?,
    };
    for page in &mut pages {
        page.bytes = maybe_downscale_page(std::mem::take(&mut page.bytes));
    }
    Ok(pages)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    /// 1×1 PNG (valid, tiny).
    const PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8,
        0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    fn write_test_cbz(names: &[&str]) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "pelta-prefetch-{}-{}.cbz",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let file = File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for name in names {
            zip.start_file(*name, opts).unwrap();
            zip.write_all(PNG).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    #[test]
    fn batch_zip_extracts_requested_pages_in_one_open() {
        let path = write_test_cbz(&["page-01.png", "page-02.png", "page-03.png", "page-04.png"]);
        let session = open_path(path.clone()).unwrap();
        let pages = pages_bytes(&session, &[0, 2, 3]).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[0].index, 0);
        assert_eq!(pages[1].index, 2);
        assert_eq!(pages[2].index, 3);
        assert_eq!(pages[0].bytes, PNG);
    }

    #[test]
    fn batch_zip_rejects_out_of_range() {
        let path = write_test_cbz(&["only.png"]);
        let session = open_path(path.clone()).unwrap();
        let err = pages_bytes(&session, &[0, 5]).unwrap_err();
        let _ = std::fs::remove_file(&path);
        assert!(err.contains("out of range"), "{err}");
    }
}
