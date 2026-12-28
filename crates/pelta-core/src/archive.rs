//! Comic archive listing and on-demand page reads.
//!
//! Format is detected from magic bytes so a misnamed `.cbz` still opens.
//! ZIP keeps a random-access handle; TAR and RAR are read in one sequential
//! pass through [`ComicArchive::read_pages`].

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::{LoadPdfError, Pdf};
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder};
use tar::Archive as TarArchive;
use zip::ZipArchive;

/// Target long-edge pixel size when rasterizing PDF comic pages.
const PDF_TARGET_LONG_EDGE: f32 = 2200.0;
const PDF_MIN_SCALE: f32 = 1.0;
const PDF_MAX_SCALE: f32 = 3.0;

/// Largest encoded page accepted from an archive. Comic pages are typically a
/// few megabytes; this is a zip-bomb ceiling, not a quality target.
pub const MAX_PAGE_BYTES: usize = 64 * 1024 * 1024;

/// Largest number of image entries listed from one archive.
pub const MAX_PAGES: usize = 10_000;

/// Largest `ComicInfo.xml` payload accepted from an archive.
pub const MAX_COMIC_INFO_BYTES: usize = 512 * 1024;

const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "bmp"];
const SNIFF_LEN: usize = 512;

/// Failure while opening an archive or reading a page.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ArchiveError {
    /// Path is not a regular file.
    #[error("file does not exist: {0}")]
    MissingFile(PathBuf),
    /// Magic bytes are not ZIP, TAR, RAR, or PDF.
    #[error("unsupported archive format: {0}")]
    UnsupportedFormat(String),
    /// Archive or a listed page is encrypted / password-protected.
    #[error("archive is encrypted or password-protected")]
    Encrypted,
    /// Archive bytes could not be parsed.
    #[error("corrupt archive: {0}")]
    Corrupt(String),
    /// Archive opened but contained no supported page images.
    #[error("no supported comic pages found in archive")]
    NoPages,
    /// Requested page index is past the listed pages.
    #[error("page index out of bounds: {0}")]
    PageOutOfBounds(usize),
    /// Listed page name was not found on a later pass through the archive.
    #[error("page not found in archive: {0}")]
    PageMissing(String),
    /// Encoded page is larger than [`MAX_PAGE_BYTES`].
    #[error("comic page exceeds {max} bytes")]
    PageTooLarge {
        /// Configured ceiling, in bytes.
        max: usize,
    },
    /// Archive listed more image entries than [`MAX_PAGES`].
    #[error("archive has too many pages (max {max})")]
    TooManyPages {
        /// Configured ceiling, in pages.
        max: usize,
    },
    /// Filesystem error while opening or reading the archive file.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Zip,
    Tar,
    Rar,
    Pdf,
}

enum Backend {
    Zip(Mutex<ZipArchive<File>>),
    Tar,
    Rar,
    Pdf(Mutex<Pdf>),
}

/// An opened comic archive: listed page names plus the file they came from.
pub struct ComicArchive {
    path: PathBuf,
    title: String,
    pages: Vec<String>,
    backend: Backend,
}

impl fmt::Debug for ComicArchive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComicArchive")
            .field("path", &self.path)
            .field("title", &self.title)
            .field("pages", &self.pages)
            .field(
                "format",
                &match self.backend {
                    Backend::Zip(_) => Format::Zip,
                    Backend::Tar => Format::Tar,
                    Backend::Rar => Format::Rar,
                    Backend::Pdf(_) => Format::Pdf,
                },
            )
            .finish()
    }
}

fn is_junk(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.contains("__macosx") || lower.contains("thumbs.db") || lower.contains(".ds_store") {
        return true;
    }
    for part in lower.split(['/', '\\']) {
        if part.starts_with('.') {
            return true;
        }
    }
    false
}

fn is_image(name: &str) -> bool {
    if is_junk(name) || name.ends_with('/') || name.ends_with('\\') {
        return false;
    }
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    IMAGE_EXTS.contains(&ext.as_str())
}

fn is_comic_info_name(name: &str) -> bool {
    if is_junk(name) || name.ends_with('/') || name.ends_with('\\') {
        return false;
    }
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    base.eq_ignore_ascii_case("comicinfo.xml")
}

fn comic_info_too_large(size: u64) -> bool {
    size > u64::try_from(MAX_COMIC_INFO_BYTES).unwrap_or(u64::MAX)
}

fn read_comic_info_limited(reader: impl Read) -> Option<Vec<u8>> {
    let limit = u64::try_from(MAX_COMIC_INFO_BYTES)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut buf = Vec::new();
    reader.take(limit).read_to_end(&mut buf).ok()?;
    if buf.len() > MAX_COMIC_INFO_BYTES {
        None
    } else {
        Some(buf)
    }
}

fn normalize_name(name: &str) -> String {
    name.replace('\\', "/")
}

/// Case-insensitive natural order so page_2 comes before page_10.
#[must_use]
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let a_lower = a.to_ascii_lowercase();
    let b_lower = b.to_ascii_lowercase();
    let mut a_chars = a_lower.chars().peekable();
    let mut b_chars = b_lower.chars().peekable();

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
                    Ordering::Equal => match a_digits.len().cmp(&b_digits.len()) {
                        Ordering::Equal => continue,
                        other => return other,
                    },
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

fn tar_checksum_matches(header: &[u8]) -> bool {
    if header.len() < SNIFF_LEN {
        return false;
    }
    let stored = parse_tar_octal(&header[148..156]);
    let Some(stored) = stored else {
        return false;
    };
    let mut sum = 0_u32;
    for (i, byte) in header[..SNIFF_LEN].iter().enumerate() {
        if (148..156).contains(&i) {
            sum = sum.saturating_add(u32::from(b' '));
        } else {
            sum = sum.saturating_add(u32::from(*byte));
        }
    }
    stored == sum
}

fn parse_tar_octal(field: &[u8]) -> Option<u32> {
    let text = std::str::from_utf8(field).ok()?;
    let trimmed = text.trim_matches(|c: char| c == '\0' || c.is_ascii_whitespace());
    if trimmed.is_empty() {
        return None;
    }
    u32::from_str_radix(trimmed, 8).ok()
}

fn sniff_format(path: &Path) -> Result<Format, ArchiveError> {
    let mut file = File::open(path)?;
    let mut buf = [0_u8; SNIFF_LEN];
    let n = file.read(&mut buf)?;
    let head = &buf[..n];

    if head.starts_with(b"%PDF-") {
        return Ok(Format::Pdf);
    }
    if head.starts_with(b"PK\x03\x04")
        || head.starts_with(b"PK\x05\x06")
        || head.starts_with(b"PK\x07\x08")
    {
        return Ok(Format::Zip);
    }
    if head.starts_with(b"Rar!\x1a\x07\x01\x00") || head.starts_with(b"Rar!\x1a\x07\x00") {
        return Ok(Format::Rar);
    }
    if n >= 262 && head[257..262] == *b"ustar" {
        return Ok(Format::Tar);
    }
    if tar_checksum_matches(head) {
        return Ok(Format::Tar);
    }
    Err(ArchiveError::UnsupportedFormat(
        "file is not a ZIP, TAR, RAR, or PDF comic".to_owned(),
    ))
}

fn push_page(pages: &mut Vec<String>, name: String) -> Result<(), ArchiveError> {
    if pages.len() >= MAX_PAGES {
        return Err(ArchiveError::TooManyPages { max: MAX_PAGES });
    }
    pages.push(name);
    Ok(())
}

fn declared_too_large(size: u64) -> bool {
    size > u64::try_from(MAX_PAGE_BYTES).unwrap_or(u64::MAX)
}

fn read_limited(reader: impl Read) -> Result<Vec<u8>, ArchiveError> {
    let limit = u64::try_from(MAX_PAGE_BYTES)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut buf = Vec::new();
    reader.take(limit).read_to_end(&mut buf)?;
    if buf.len() > MAX_PAGE_BYTES {
        return Err(ArchiveError::PageTooLarge {
            max: MAX_PAGE_BYTES,
        });
    }
    Ok(buf)
}

fn zip_error(err: zip::result::ZipError) -> ArchiveError {
    match err {
        zip::result::ZipError::Io(io) => ArchiveError::Io(io),
        zip::result::ZipError::InvalidPassword => ArchiveError::Encrypted,
        zip::result::ZipError::UnsupportedArchive(msg)
            if msg.to_ascii_lowercase().contains("encrypt")
                || msg.to_ascii_lowercase().contains("password") =>
        {
            ArchiveError::Encrypted
        }
        other => ArchiveError::Corrupt(other.to_string()),
    }
}

fn rar_error(err: &unrar_ng::error::UnrarError) -> ArchiveError {
    let text = err.to_string();
    let lower = text.to_ascii_lowercase();
    if lower.contains("password") || lower.contains("encrypt") || lower.contains("bad password") {
        ArchiveError::Encrypted
    } else {
        ArchiveError::Corrupt(text)
    }
}

fn list_zip(archive: &mut ZipArchive<File>) -> Result<Vec<String>, ArchiveError> {
    let mut pages = Vec::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(zip_error)?;
        if entry.encrypted() {
            return Err(ArchiveError::Encrypted);
        }
        if entry.is_dir() {
            continue;
        }
        let name = normalize_name(entry.name());
        if is_image(&name) {
            if declared_too_large(entry.size()) {
                return Err(ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES,
                });
            }
            push_page(&mut pages, name)?;
        }
    }
    Ok(pages)
}

fn list_tar(path: &Path) -> Result<Vec<String>, ArchiveError> {
    let file = File::open(path)?;
    let mut archive = TarArchive::new(file);
    let mut pages = Vec::new();
    let entries = archive
        .entries()
        .map_err(|e| ArchiveError::Corrupt(e.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|e| ArchiveError::Corrupt(e.to_string()))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let name = normalize_name(
            &entry
                .path()
                .map_err(|e| ArchiveError::Corrupt(e.to_string()))?
                .to_string_lossy(),
        );
        if is_image(&name) {
            let size = entry
                .header()
                .size()
                .map_err(|e| ArchiveError::Corrupt(e.to_string()))?;
            if declared_too_large(size) {
                return Err(ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES,
                });
            }
            push_page(&mut pages, name)?;
        }
    }
    Ok(pages)
}

fn list_rar(path: &Path) -> Result<Vec<String>, ArchiveError> {
    let archive = unrar_ng::Archive::new(path)
        .open_for_listing()
        .map_err(|e| rar_error(&e))?;
    let mut pages = Vec::new();
    for result in archive {
        let header = result.map_err(|e| rar_error(&e))?;
        if header.is_encrypted() {
            return Err(ArchiveError::Encrypted);
        }
        if header.is_directory() {
            continue;
        }
        let name = normalize_name(&header.filename.to_string_lossy());
        if is_image(&name) {
            if declared_too_large(header.unpacked_size) {
                return Err(ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES,
                });
            }
            push_page(&mut pages, name)?;
        }
    }
    Ok(pages)
}

fn collect_wanted(
    pages: &[String],
    indices: &[usize],
) -> Result<Vec<(usize, String)>, ArchiveError> {
    let mut wanted = Vec::with_capacity(indices.len());
    for &index in indices {
        let name = pages
            .get(index)
            .ok_or(ArchiveError::PageOutOfBounds(index))?;
        wanted.push((index, name.clone()));
    }
    Ok(wanted)
}

fn read_zip_pages(
    archive: &Mutex<ZipArchive<File>>,
    wanted: &[(usize, String)],
) -> Result<Vec<(usize, Vec<u8>)>, ArchiveError> {
    let mut zip = archive
        .lock()
        .map_err(|_| ArchiveError::Corrupt("zip handle lock poisoned".to_owned()))?;
    let mut out = Vec::with_capacity(wanted.len());
    for (index, name) in wanted {
        let entry = zip.by_name(name).map_err(|err| match err {
            zip::result::ZipError::FileNotFound => ArchiveError::PageMissing(name.clone()),
            other => zip_error(other),
        })?;
        if entry.encrypted() {
            return Err(ArchiveError::Encrypted);
        }
        if declared_too_large(entry.size()) {
            return Err(ArchiveError::PageTooLarge {
                max: MAX_PAGE_BYTES,
            });
        }
        out.push((*index, read_limited(entry)?));
    }
    Ok(out)
}

fn read_tar_pages(
    path: &Path,
    wanted: &[(usize, String)],
) -> Result<Vec<(usize, Vec<u8>)>, ArchiveError> {
    let mut remaining: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, name) in wanted {
        remaining.entry(name.as_str()).or_default().push(*index);
    }
    let file = File::open(path)?;
    let mut archive = TarArchive::new(file);
    let mut found: HashMap<usize, Vec<u8>> = HashMap::new();
    let entries = archive
        .entries()
        .map_err(|e| ArchiveError::Corrupt(e.to_string()))?;
    for entry in entries {
        if remaining.is_empty() {
            break;
        }
        let mut entry = entry.map_err(|e| ArchiveError::Corrupt(e.to_string()))?;
        let name = normalize_name(
            &entry
                .path()
                .map_err(|e| ArchiveError::Corrupt(e.to_string()))?
                .to_string_lossy(),
        );
        if let Some(indices) = remaining.remove(name.as_str()) {
            let size = entry
                .header()
                .size()
                .map_err(|e| ArchiveError::Corrupt(e.to_string()))?;
            if declared_too_large(size) {
                return Err(ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES,
                });
            }
            let bytes = read_limited(&mut entry)?;
            for index in indices {
                found.insert(index, bytes.clone());
            }
        }
    }
    finish_wanted(wanted, found)
}

fn read_rar_pages(
    path: &Path,
    wanted: &[(usize, String)],
) -> Result<Vec<(usize, Vec<u8>)>, ArchiveError> {
    let mut remaining: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, name) in wanted {
        remaining.entry(name.clone()).or_default().push(*index);
    }
    let mut archive = unrar_ng::Archive::new(path)
        .open_for_processing()
        .map_err(|e| rar_error(&e))?;
    let mut found: HashMap<usize, Vec<u8>> = HashMap::new();

    loop {
        if remaining.is_empty() {
            break;
        }
        let header = match archive.read_header() {
            Ok(Some(header)) => header,
            Ok(None) => break,
            Err(err) => return Err(rar_error(&err)),
        };
        if header.entry().is_encrypted() {
            return Err(ArchiveError::Encrypted);
        }
        let name = normalize_name(&header.entry().filename.to_string_lossy());
        if let Some(indices) = remaining.remove(&name) {
            if declared_too_large(header.entry().unpacked_size) {
                return Err(ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES,
                });
            }
            let (data, rest) = header.read().map_err(|e| rar_error(&e))?;
            if data.len() > MAX_PAGE_BYTES {
                return Err(ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES,
                });
            }
            for index in indices {
                found.insert(index, data.clone());
            }
            archive = rest;
        } else {
            archive = header.skip().map_err(|e| rar_error(&e))?;
        }
    }
    finish_wanted(wanted, found)
}

fn open_pdf(path: &Path) -> Result<(Vec<String>, Pdf), ArchiveError> {
    let bytes = std::fs::read(path)?;
    let pdf = Pdf::new(Arc::new(bytes)).map_err(|err| match err {
        LoadPdfError::Decryption(_) => ArchiveError::Encrypted,
        LoadPdfError::Invalid => ArchiveError::Corrupt("invalid PDF document".to_owned()),
    })?;
    let count = pdf.pages().len();
    if count > MAX_PAGES {
        return Err(ArchiveError::TooManyPages { max: MAX_PAGES });
    }
    let pages = (1..=count).map(|n| format!("page-{n:04}.png")).collect();
    Ok((pages, pdf))
}

fn read_pdf_pages(
    pdf: &Mutex<Pdf>,
    wanted: &[(usize, String)],
) -> Result<Vec<(usize, Vec<u8>)>, ArchiveError> {
    let pdf = pdf
        .lock()
        .map_err(|_| ArchiveError::Corrupt("pdf handle lock poisoned".to_owned()))?;
    let pages = pdf.pages();
    let cache = RenderCache::new();
    let interp = InterpreterSettings::default();
    let render_settings = RenderSettings::default();
    let mut out = Vec::with_capacity(wanted.len());

    for (index, _) in wanted {
        let page = pages
            .get(*index)
            .ok_or(ArchiveError::PageOutOfBounds(*index))?;
        let (w, h) = page.render_dimensions();
        let long_edge = w.max(h).max(1.0);
        let scale = (PDF_TARGET_LONG_EDGE / long_edge).clamp(PDF_MIN_SCALE, PDF_MAX_SCALE);
        let pixmap = hayro::render(
            page,
            &cache,
            &interp,
            &render_settings,
            &PixmapSettings {
                x_scale: scale,
                y_scale: scale,
                bg_color: hayro::vello_cpu::color::palette::css::WHITE,
            },
        );
        let width = u32::from(pixmap.width());
        let height = u32::from(pixmap.height());
        let mut encoded = Vec::new();
        let encoder =
            PngEncoder::new_with_quality(&mut encoded, CompressionType::Fast, FilterType::Sub);
        encoder
            .write_image(
                pixmap.data_as_u8_slice(),
                width,
                height,
                ExtendedColorType::Rgba8,
            )
            .map_err(|err| ArchiveError::Corrupt(err.to_string()))?;
        if encoded.len() > MAX_PAGE_BYTES {
            return Err(ArchiveError::PageTooLarge {
                max: MAX_PAGE_BYTES,
            });
        }
        out.push((*index, encoded));
    }
    Ok(out)
}

fn finish_wanted(
    wanted: &[(usize, String)],
    mut found: HashMap<usize, Vec<u8>>,
) -> Result<Vec<(usize, Vec<u8>)>, ArchiveError> {
    let mut out = Vec::with_capacity(wanted.len());
    for (index, name) in wanted {
        let bytes = found
            .remove(index)
            .ok_or_else(|| ArchiveError::PageMissing(name.clone()))?;
        out.push((*index, bytes));
    }
    Ok(out)
}

impl ComicArchive {
    /// Lists image entries in `path` (CBR / CBZ / CBT / PDF / ZIP / RAR / TAR).
    ///
    /// Format is sniffed from magic bytes, so a TAR renamed to `.cbz` still
    /// opens. PDF pages are rasterized on demand via `hayro`.
    ///
    /// # Errors
    ///
    /// Returns [`ArchiveError`] if the file is missing, the format is
    /// unsupported, the archive is encrypted or corrupt, no supported pages
    /// are found, a page exceeds [`MAX_PAGE_BYTES`], or the page list exceeds
    /// [`MAX_PAGES`].
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ArchiveError> {
        let path = path.as_ref();
        if !path.is_file() {
            return Err(ArchiveError::MissingFile(path.to_path_buf()));
        }

        let format = sniff_format(path)?;
        let (pages, backend) = match format {
            Format::Zip => {
                let file = File::open(path)?;
                let mut archive = ZipArchive::new(file).map_err(zip_error)?;
                let pages = list_zip(&mut archive)?;
                (pages, Backend::Zip(Mutex::new(archive)))
            }
            Format::Tar => (list_tar(path)?, Backend::Tar),
            Format::Rar => (list_rar(path)?, Backend::Rar),
            Format::Pdf => {
                let (pages, pdf) = open_pdf(path)?;
                (pages, Backend::Pdf(Mutex::new(pdf)))
            }
        };

        let mut pages = pages;
        if pages.is_empty() {
            return Err(ArchiveError::NoPages);
        }
        pages.sort_by(|a, b| natural_cmp(a, b));

        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Comic")
            .to_owned();

        Ok(Self {
            path: path.to_path_buf(),
            title,
            pages,
            backend,
        })
    }

    /// Filesystem path of the archive.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Display title, from the file stem.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Number of listed pages.
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Listed page paths in natural order.
    #[must_use]
    pub fn pages(&self) -> &[String] {
        &self.pages
    }

    /// Reads the encoded bytes of page `index`.
    ///
    /// Encoded size is capped at [`MAX_PAGE_BYTES`].
    ///
    /// # Errors
    ///
    /// Returns [`ArchiveError`] if the index is out of range, the page is
    /// missing, encrypted, or larger than [`MAX_PAGE_BYTES`].
    pub fn read_page(&self, index: usize) -> Result<Vec<u8>, ArchiveError> {
        let mut pages = self.read_pages(&[index])?;
        pages
            .pop()
            .map(|(_, bytes)| bytes)
            .ok_or(ArchiveError::PageOutOfBounds(index))
    }

    /// Reads several pages, returning `(index, bytes)` in the requested order.
    ///
    /// ZIP uses the open random-access handle. TAR and RAR walk the archive
    /// once, which is the prefetch-friendly path for sequential formats.
    ///
    /// # Errors
    ///
    /// Returns [`ArchiveError`] if any index is out of range, a page is
    /// missing, encrypted, or larger than [`MAX_PAGE_BYTES`].
    pub fn read_pages(&self, indices: &[usize]) -> Result<Vec<(usize, Vec<u8>)>, ArchiveError> {
        if indices.is_empty() {
            return Ok(Vec::new());
        }
        let wanted = collect_wanted(&self.pages, indices)?;
        match &self.backend {
            Backend::Zip(archive) => read_zip_pages(archive, &wanted),
            Backend::Tar => read_tar_pages(&self.path, &wanted),
            Backend::Rar => read_rar_pages(&self.path, &wanted),
            Backend::Pdf(pdf) => read_pdf_pages(pdf, &wanted),
        }
    }

    /// Reads and parses `ComicInfo.xml` when the archive contains one.
    ///
    /// The filename match is case-insensitive and may live in any folder.
    /// Missing, oversized, unreadable, or malformed metadata returns `None`
    /// without failing the archive open.
    #[must_use]
    pub fn read_comic_info(&self) -> Option<crate::ComicMetadata> {
        let bytes = match &self.backend {
            Backend::Zip(archive) => read_zip_comic_info(archive),
            Backend::Tar => read_tar_comic_info(&self.path),
            Backend::Rar => read_rar_comic_info(&self.path),
            Backend::Pdf(_) => None,
        }?;
        crate::parse_comic_info_xml(&bytes)
    }
}

fn read_zip_comic_info(archive: &Mutex<ZipArchive<File>>) -> Option<Vec<u8>> {
    let mut zip = archive.lock().ok()?;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).ok()?;
        if entry.encrypted() || entry.is_dir() {
            continue;
        }
        let name = normalize_name(entry.name());
        if !is_comic_info_name(&name) {
            continue;
        }
        if comic_info_too_large(entry.size()) {
            return None;
        }
        return read_comic_info_limited(entry);
    }
    None
}

fn read_tar_comic_info(path: &Path) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let mut archive = TarArchive::new(file);
    let entries = archive.entries().ok()?;
    for entry in entries {
        let mut entry = entry.ok()?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let name = normalize_name(&entry.path().ok()?.to_string_lossy());
        if !is_comic_info_name(&name) {
            continue;
        }
        let size = entry.header().size().ok()?;
        if comic_info_too_large(size) {
            return None;
        }
        return read_comic_info_limited(&mut entry);
    }
    None
}

fn read_rar_comic_info(path: &Path) -> Option<Vec<u8>> {
    let mut archive = unrar_ng::Archive::new(path).open_for_processing().ok()?;
    loop {
        let Ok(Some(header)) = archive.read_header() else {
            return None;
        };
        if header.entry().is_encrypted() {
            return None;
        }
        let name = normalize_name(&header.entry().filename.to_string_lossy());
        if is_comic_info_name(&name) {
            if comic_info_too_large(header.entry().unpacked_size) {
                return None;
            }
            let (data, _) = header.read().ok()?;
            if data.len() > MAX_COMIC_INFO_BYTES {
                return None;
            }
            return Some(data);
        }
        archive = header.skip().ok()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/archive")
            .join(name)
    }

    fn temp_path(suffix: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "pelta-archive-{}-{nanos}-{suffix}",
            std::process::id()
        ))
    }

    #[test]
    fn test_natural_sort() {
        let mut list = vec![
            "page_10.jpg".to_string(),
            "page_2.jpg".to_string(),
            "page_1.jpg".to_string(),
            "page_20.jpg".to_string(),
        ];
        list.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            list,
            vec!["page_1.jpg", "page_2.jpg", "page_10.jpg", "page_20.jpg"]
        );
    }

    #[test]
    fn open_missing_file_is_an_error() {
        let err = ComicArchive::open("/no/such/comic.cbz").unwrap_err();
        assert!(matches!(err, ArchiveError::MissingFile(_)), "{err}");
    }

    #[test]
    fn open_fixture_filters_junk_and_sorts_naturally() {
        let comic = ComicArchive::open(fixture("tiny.cbz")).expect("open tiny.cbz");
        assert_eq!(comic.page_count(), 2);
        assert_eq!(comic.pages(), ["page_2.png", "page_10.png"]);
        assert_eq!(comic.title(), "tiny");

        let page0 = comic.read_page(0).expect("read page 0");
        let page1 = comic.read_page(1).expect("read page 1");
        assert_ne!(page0.len(), 0, "page 0 encoded bytes");
        assert_ne!(page1.len(), 0, "page 1 encoded bytes");
        assert_eq!(&page0[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&page1[..8], b"\x89PNG\r\n\x1a\n");
        assert_ne!(page0, page1);

        let err = comic.read_page(99).unwrap_err();
        assert!(matches!(err, ArchiveError::PageOutOfBounds(99)), "{err}");
    }

    #[test]
    fn read_pages_returns_requested_order() {
        let comic = ComicArchive::open(fixture("tiny.cbz")).expect("open tiny.cbz");
        let pages = comic.read_pages(&[1, 0]).expect("read_pages");
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].0, 1);
        assert_eq!(pages[1].0, 0);
        assert_eq!(pages[0].1, comic.read_page(1).unwrap());
        assert_eq!(pages[1].1, comic.read_page(0).unwrap());
    }

    #[test]
    fn cbt_and_misnamed_tar_cbz_open() {
        let cbt = ComicArchive::open(fixture("tiny.cbt")).expect("open tiny.cbt");
        assert_eq!(cbt.pages(), ["page_2.png", "page_10.png"]);
        let misnamed = ComicArchive::open(fixture("misnamed-tar.cbz")).expect("misnamed tar");
        assert_eq!(misnamed.page_count(), 2);
        let bytes = misnamed.read_page(0).expect("read misnamed");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn nested_natural_sort_skips_junk() {
        let comic = ComicArchive::open(fixture("nested.cbz")).expect("nested");
        assert_eq!(
            comic.pages(),
            [
                "chapter2/page_2.png",
                "chapter2/page_10.png",
                "chapter10/page_1.png"
            ]
        );
    }

    #[test]
    fn pdf_stub_is_corrupt_and_valid_pdf_renders_pages() {
        let err = ComicArchive::open(fixture("stub.pdf")).unwrap_err();
        assert!(matches!(err, ArchiveError::Corrupt(_)), "{err}");

        let path = temp_path("valid.pdf");
        let pdf_bytes = build_minimal_two_page_pdf();
        fs::write(&path, pdf_bytes).expect("write pdf");
        let comic = ComicArchive::open(&path).expect("open valid pdf");
        let _ = fs::remove_file(&path);

        assert_eq!(comic.page_count(), 2);
        let pages = comic.read_pages(&[1, 0]).expect("render pdf pages");
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].0, 1);
        assert_eq!(pages[1].0, 0);
        for (_, bytes) in &pages {
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
            let decoded = crate::decode_rgba(bytes).expect("decode pdf png");
            assert!(decoded.width() > 0 && decoded.height() > 0);
        }
        assert_eq!(comic.read_comic_info(), None);
    }

    fn build_minimal_two_page_pdf() -> Vec<u8> {
        let mut pdf = Vec::new();
        pdf.extend_from_slice(b"%PDF-1.4\n");
        let objects: &[&[u8]] = &[
            b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
            b"2 0 obj\n<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>\nendobj\n",
            b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] >>\nendobj\n",
            b"4 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] >>\nendobj\n",
        ];
        let mut offsets = Vec::with_capacity(objects.len());
        for obj in objects {
            offsets.push(pdf.len());
            pdf.extend_from_slice(obj);
        }
        let xref_pos = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
        for off in offsets {
            pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
                objects.len() + 1
            )
            .as_bytes(),
        );
        pdf
    }

    #[test]
    fn corrupt_archive_is_an_error() {
        let err = ComicArchive::open(fixture("corrupt.cbz")).unwrap_err();
        assert!(matches!(err, ArchiveError::Corrupt(_)), "{err}");
    }

    #[test]
    fn rar3_and_rar5_cbr_read_pages() {
        for name in ["tiny-rar3.cbr", "tiny-rar5.cbr"] {
            let comic = ComicArchive::open(fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(comic.page_count() >= 2, "{name} pages {:?}", comic.pages());
            let pages = comic
                .read_pages(&[0, 1])
                .unwrap_or_else(|e| panic!("{name} read: {e}"));
            assert_eq!(pages.len(), 2);
            assert!(!pages[0].1.is_empty(), "{name} page 0");
            assert!(!pages[1].1.is_empty(), "{name} page 1");
        }
    }

    #[test]
    fn rar_magic_without_rar_cli_is_detected() {
        let rar3 = fs::read(fixture("tiny-rar3.cbr")).expect("rar3");
        let rar5 = fs::read(fixture("tiny-rar5.cbr")).expect("rar5");
        assert!(rar3.starts_with(b"Rar!\x1a\x07\x00"), "rar3 magic");
        assert!(rar5.starts_with(b"Rar!\x1a\x07\x01\x00"), "rar5 magic");
    }

    #[test]
    fn encrypted_zip_is_rejected() {
        let path = temp_path("secret.cbz");
        {
            let file = File::create(&path).expect("create");
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .with_aes_encryption(zip::AesMode::Aes256, "hunter2");
            zip.start_file("page_1.png", opts).expect("start");
            zip.write_all(b"\x89PNG\r\n\x1a\n").expect("write");
            zip.finish().expect("finish");
        }
        let err = ComicArchive::open(&path).unwrap_err();
        let _ = fs::remove_file(&path);
        assert!(matches!(err, ArchiveError::Encrypted), "{err}");
    }

    #[test]
    fn page_too_large_is_rejected() {
        let path = temp_path("huge.cbz");
        {
            let file = File::create(&path).expect("create");
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("page_1.png", opts).expect("start");
            let chunk = vec![0_u8; 1024 * 1024];
            for _ in 0..=64 {
                zip.write_all(&chunk).expect("write chunk");
            }
            zip.finish().expect("finish");
        }
        let err = ComicArchive::open(&path).unwrap_err();
        let _ = fs::remove_file(&path);
        assert!(
            matches!(
                err,
                ArchiveError::PageTooLarge {
                    max: MAX_PAGE_BYTES
                }
            ),
            "{err}"
        );
    }

    #[test]
    fn read_comic_info_finds_case_insensitive_nested_xml() {
        let path = temp_path("comicinfo.cbz");
        {
            let file = File::create(&path).expect("create");
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("page_1.png", opts).expect("page");
            zip.write_all(b"\x89PNG\r\n\x1a\n").expect("png");
            zip.start_file("Meta/comicinfo.xml", opts).expect("xml");
            zip.write_all(
                br"<ComicInfo><Series>Saga</Series><Writer>Vaughan</Writer><Year>2012</Year></ComicInfo>",
            )
            .expect("write xml");
            zip.finish().expect("finish");
        }
        let comic = ComicArchive::open(&path).expect("open");
        let meta = comic.read_comic_info().expect("comicinfo");
        let _ = fs::remove_file(&path);
        assert_eq!(meta.series.as_deref(), Some("Saga"));
        assert_eq!(meta.writer.as_deref(), Some("Vaughan"));
        assert_eq!(meta.year, Some(2012));
    }

    #[test]
    fn read_comic_info_missing_or_malformed_is_none() {
        let tiny = ComicArchive::open(fixture("tiny.cbz")).expect("tiny");
        assert_eq!(tiny.read_comic_info(), None);

        let path = temp_path("bad-comicinfo.cbz");
        {
            let file = File::create(&path).expect("create");
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("page_1.png", opts).expect("page");
            zip.write_all(b"\x89PNG\r\n\x1a\n").expect("png");
            zip.start_file("ComicInfo.xml", opts).expect("xml");
            zip.write_all(b"<ComicInfo><Title>Broken")
                .expect("write xml");
            zip.finish().expect("finish");
        }
        let comic = ComicArchive::open(&path).expect("open");
        let meta = comic.read_comic_info();
        let _ = fs::remove_file(&path);
        assert_eq!(meta, None);
    }
}
