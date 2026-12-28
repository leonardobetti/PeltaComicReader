//! Lazy JPEG cover thumbnail cache keyed by fingerprint and mtime.

use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ExtendedColorType, ImageEncoder};

use crate::archive::ComicArchive;
use crate::image_proc::decode_rgba;

use super::LibraryError;

/// Cover thumbnails are scaled to this maximum width, preserving aspect ratio.
pub const THUMB_MAX_WIDTH: u32 = 360;

const JPEG_QUALITY: u8 = 82;

static THUMB_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// On-disk JPEG thumbnail cache.
#[derive(Debug, Clone)]
pub struct ThumbnailCache {
    dir: PathBuf,
}

impl ThumbnailCache {
    /// Create `dir` if needed and wrap it as a cache.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the directory cannot be created.
    pub fn new(dir: PathBuf) -> Result<Self, LibraryError> {
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    /// Cache directory.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Path of a cached JPEG for `key`, if the file exists.
    #[must_use]
    pub fn get_cached_thumb(&self, key: &str) -> Option<PathBuf> {
        let path = self.dir.join(format!("{key}.jpg"));
        path.is_file().then_some(path)
    }

    /// Return the cached JPEG, or build it from page 0 of `comic_path`.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the archive cannot be read, the page cannot
    /// be decoded, or the JPEG cannot be written.
    pub fn ensure_thumb(&self, comic_path: &Path, key: &str) -> Result<PathBuf, LibraryError> {
        if let Some(cached) = self.get_cached_thumb(key) {
            return Ok(cached);
        }

        let archive = ComicArchive::open(comic_path)?;
        let page = archive.read_page(0)?;
        let rgba = decode_rgba(&page)?;
        let (src_w, src_h) = rgba.dimensions();
        let thumb = if src_w > THUMB_MAX_WIDTH {
            let new_h = scaled_height(src_w, src_h, THUMB_MAX_WIDTH);
            image::imageops::resize(&rgba, THUMB_MAX_WIDTH, new_h, FilterType::Lanczos3)
        } else {
            rgba
        };

        let rgb = image::DynamicImage::ImageRgba8(thumb).to_rgb8();
        let dest = self.dir.join(format!("{key}.jpg"));
        let seq = THUMB_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = self
            .dir
            .join(format!("{key}.{}.{seq}.jpg.tmp", std::process::id()));
        {
            let file = File::create(&tmp)?;
            let mut writer = BufWriter::new(file);
            let encoder = JpegEncoder::new_with_quality(&mut writer, JPEG_QUALITY);
            encoder.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        if dest.exists() {
            fs::remove_file(&dest)?;
        }
        fs::rename(&tmp, &dest)?;
        Ok(dest)
    }

    /// Remove every file in the cache directory.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the directory cannot be read or a file
    /// cannot be deleted.
    pub fn clear_cache(&self) -> Result<(), LibraryError> {
        if !self.dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }
}

/// Cache key derived from `(fingerprint, modified_at)`.
#[must_use]
pub fn thumb_cache_key(fingerprint: &str, modified_at: i64) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(fingerprint.as_bytes());
    hasher.update(&modified_at.to_le_bytes());
    hasher.finalize().to_hex().to_string()
}

fn scaled_height(src_w: u32, src_h: u32, max_w: u32) -> u32 {
    if src_w == 0 {
        return src_h.max(1);
    }
    let height = u64::from(src_h)
        .saturating_mul(u64::from(max_w))
        .saturating_div(u64::from(src_w));
    u32::try_from(height).unwrap_or(u32::MAX).max(1)
}
