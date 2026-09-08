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

enum PageSource {
    Zip(ZipArchive<File>),
    Tar(TarArchive<File>),
    Rar { cache: HashMap<usize, Vec<u8>> },
}

pub struct ComicSession {
    path: PathBuf,
    /// Entry names inside the archive, sorted, images only.
    pages: Vec<String>,
    source: PageSource,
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

fn collect_zip_pages(archive: &mut ZipArchive<File>) -> Result<Vec<String>, String> {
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

fn collect_tar_pages(archive: &mut TarArchive<File>) -> Result<Vec<String>, String> {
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

fn read_zip_page(archive: &mut ZipArchive<File>, entry_name: &str) -> Result<Vec<u8>, String> {
    let mut entry = archive.by_name(entry_name).map_err(|e| e.to_string())?;
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn read_tar_page(archive: &mut TarArchive<File>, entry_name: &str) -> Result<Vec<u8>, String> {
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
    let ext = extension_of(&path);
    match ext.as_deref() {
        Some("cbz") | Some("zip") => {
            let file = File::open(&path).map_err(|e| e.to_string())?;
            let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
            let pages = collect_zip_pages(&mut archive)?;
            if pages.is_empty() {
                return Err("No images found in this comic archive".into());
            }
            Ok(ComicSession {
                path,
                pages,
                source: PageSource::Zip(archive),
            })
        }
        Some("cbt") | Some("tar") => {
            let file = File::open(&path).map_err(|e| e.to_string())?;
            let mut archive = TarArchive::new(file);
            let pages = collect_tar_pages(&mut archive)?;
            if pages.is_empty() {
                return Err("No images found in this comic archive".into());
            }
            Ok(ComicSession {
                path,
                pages,
                source: PageSource::Tar(archive),
            })
        }
        Some("cbr") | Some("rar") => {
            let pages = list_rar_pages(&path)?;
            if pages.is_empty() {
                return Err("No images found in this comic archive".into());
            }
            Ok(ComicSession {
                path,
                pages,
                source: PageSource::Rar {
                    cache: HashMap::new(),
                },
            })
        }
        other => Err(format!(
            "Unsupported format: {}. Use .cbr, .cbz, .cbt, or .pdf",
            other.unwrap_or("(none)")
        )),
    }
}

pub fn page_bytes(session: &mut ComicSession, index: usize) -> Result<Vec<u8>, String> {
    let entry = session
        .pages
        .get(index)
        .ok_or_else(|| format!("Page index out of range: {index}"))?
        .clone();
    let path = session.path.clone();
    match &mut session.source {
        PageSource::Zip(archive) => read_zip_page(archive, &entry),
        PageSource::Tar(archive) => read_tar_page(archive, &entry),
        PageSource::Rar { cache } => {
            if let Some(bytes) = cache.get(&index) {
                return Ok(bytes.clone());
            }
            let bytes = read_rar_page(&path, &entry)?;
            cache.insert(index, bytes.clone());
            Ok(bytes)
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn write_test_zip(path: &Path) {
        let file = File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = SimpleFileOptions::default();
        zip.start_file("2.jpg", opts).unwrap();
        zip.write_all(&[0xff, 0xd8, 0xff, 0xdb, 1]).unwrap();
        zip.start_file("10.jpg", opts).unwrap();
        zip.write_all(&[0xff, 0xd8, 0xff, 0xdb, 2]).unwrap();
        zip.finish().unwrap();
    }

    #[test]
    fn zip_keeps_handle_and_rereads_the_same_page() {
        let dir = std::env::temp_dir().join("pelta-zip-handle-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.cbz");
        write_test_zip(&path);

        let mut session = open_path(path.clone()).unwrap();
        assert_eq!(info(&session).page_count, 2);
        let first = page_bytes(&mut session, 0).unwrap();
        let second = page_bytes(&mut session, 1).unwrap();
        let first_again = page_bytes(&mut session, 0).unwrap();
        assert_eq!(first, first_again);
        assert_ne!(first, second);

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn natural_sort_puts_page_2_before_page_10() {
        let mut pages = vec!["page_10.jpg".into(), "page_2.jpg".into()];
        sort_pages(&mut pages);
        assert_eq!(pages, ["page_2.jpg", "page_10.jpg"]);
    }
}
