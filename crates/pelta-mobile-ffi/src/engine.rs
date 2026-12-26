//! Host-testable mobile engine: library JSON plus an archive handle registry.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::BufWriter;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder, RgbaImage};
use pelta_core::image_proc::fit_contain;
use pelta_core::{
    decode_rgba, detect_page, process_decoded_rgba, ComicArchive, ComicRecord, FolderSummary,
    ImageProcessingSettings, Library, LibraryConfig, LibraryFilter, LibraryNode, LibrarySort,
    ReadStatus,
};
use serde_json::{json, Value};

/// Directories the Android app passes on every library call.
#[derive(Debug, Clone)]
pub struct LibraryPaths {
    /// Folder that holds the user's comics.
    pub root_dir: PathBuf,
    /// App data directory; SQLite lives at `library.db`.
    pub data_dir: PathBuf,
    /// App cache directory; thumbs and rendered pages live here.
    pub cache_dir: PathBuf,
}

/// Arguments for [`MobileEngine::render_page`].
#[derive(Debug, Clone)]
pub struct RenderRequest {
    /// Handle returned by [`MobileEngine::open_comic`].
    pub handle_id: u64,
    /// 0-based page index.
    pub page_index: u32,
    /// Viewport width in physical pixels.
    pub target_w: u32,
    /// Viewport height in physical pixels.
    pub target_h: u32,
    /// JSON [`ImageProcessingSettings`], or empty for defaults.
    pub settings_json: String,
    /// Cache directory that receives `pages/*.jpg`.
    pub cache_dir: PathBuf,
}

/// Open archives keyed by the handle returned to the UI.
#[derive(Debug, Default)]
pub struct MobileEngine {
    next_handle: Mutex<u64>,
    archives: Mutex<HashMap<u64, Arc<ComicArchive>>>,
}

impl MobileEngine {
    /// Empty engine with no open comics.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_handle: Mutex::new(1),
            archives: Mutex::new(HashMap::new()),
        }
    }

    /// Scan `root_dir` and return `{ folders, comics }`.
    #[must_use]
    pub fn scan_library(&self, paths: &LibraryPaths) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library.scan().map_err(|err| err.to_string())?;
            let nodes = library
                .list_nodes_in_folder("", &LibraryFilter::default(), LibrarySort::TitleAsc)
                .map_err(|err| err.to_string())?;
            let folders: Vec<Value> = nodes
                .iter()
                .filter_map(|node| match node {
                    LibraryNode::Folder(folder) => Some(folder_json(folder)),
                    LibraryNode::Comic(_) => None,
                })
                .collect();
            let comics = library
                .search_comics("", LibrarySort::TitleAsc)
                .map_err(|err| err.to_string())?;
            Ok(json!({
                "folders": folders,
                "comics": comics.iter().map(comic_json).collect::<Vec<_>>(),
            }))
        })
    }

    /// List one folder: `{ nodes, continueReading }`.
    #[must_use]
    pub fn list_folder(&self, paths: &LibraryPaths, rel_path: &str) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            let nodes = library
                .list_nodes_in_folder(rel_path, &LibraryFilter::default(), LibrarySort::Recent)
                .map_err(|err| err.to_string())?;
            let continue_reading = library
                .continue_reading(24)
                .map_err(|err| err.to_string())?;
            Ok(json!({
                "nodes": nodes.iter().map(node_json).collect::<Vec<_>>(),
                "continueReading": continue_reading.iter().map(comic_json).collect::<Vec<_>>(),
            }))
        })
    }

    /// Search comics by title or relative path.
    #[must_use]
    pub fn search_comics(&self, paths: &LibraryPaths, query: &str) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            let comics = library
                .search_comics(query, LibrarySort::TitleAsc)
                .map_err(|err| err.to_string())?;
            Ok(json!({
                "comics": comics.iter().map(comic_json).collect::<Vec<_>>(),
            }))
        })
    }

    /// Ensure a cover JPEG exists and return `{ path }`.
    #[must_use]
    pub fn ensure_thumb(&self, paths: &LibraryPaths, comic_id: i64) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            let comic = library
                .get_comic(comic_id)
                .map_err(|err| err.to_string())?
                .ok_or_else(|| format!("comic {comic_id} not found"))?;
            let path = library
                .ensure_thumb(&comic)
                .map_err(|err| err.to_string())?;
            Ok(json!({ "path": path_string(&path) }))
        })
    }

    /// Open a comic archive and return `{ handleId, pageCount, title }`.
    #[must_use]
    pub fn open_comic(&self, path: &str) -> String {
        json_call(|| {
            let archive = ComicArchive::open(path).map_err(|err| err.to_string())?;
            let page_count = archive.page_count();
            let title = archive.title().to_owned();
            let handle_id = self.insert_archive(Arc::new(archive))?;
            Ok(json!({
                "handleId": handle_id,
                "pageCount": page_count,
                "title": title,
            }))
        })
    }

    /// Decode, optionally matte, process, and write a cached JPEG page.
    #[must_use]
    pub fn render_page(&self, request: &RenderRequest) -> String {
        json_call(|| {
            let archive = self.archive(request.handle_id)?;
            let page_index = usize::try_from(request.page_index)
                .map_err(|_| "page index out of range".to_owned())?;
            let encoded = archive
                .read_page(page_index)
                .map_err(|err| err.to_string())?;
            let decoded = decode_rgba(&encoded).map_err(|err| err.to_string())?;
            let settings = parse_settings(&request.settings_json)?;
            let matte = if settings.auto_matte {
                detect_page(&decoded).map(|rgb| rgb.0)
            } else {
                None
            };
            let (fit_w, fit_h) = fit_contain(
                decoded.width(),
                decoded.height(),
                request.target_w.max(1),
                request.target_h.max(1),
            );
            let processed = process_decoded_rgba(&decoded, fit_w, fit_h, settings)
                .map_err(|err| err.to_string())?;
            let pages_dir = request.cache_dir.join("pages");
            fs::create_dir_all(&pages_dir).map_err(|err| err.to_string())?;
            let file_name = format!(
                "{}_{}_{}x{}.jpg",
                request.handle_id, request.page_index, processed.width, processed.height
            );
            let dest = pages_dir.join(&file_name);
            write_jpeg_atomic(&dest, &processed.rgba, processed.width, processed.height)?;
            prune_page_cache(&pages_dir, &dest);
            Ok(json!({
                "path": path_string(&dest),
                "width": processed.width,
                "height": processed.height,
                "naturalWidth": processed.natural_width,
                "naturalHeight": processed.natural_height,
                "matteRgb": matte.map(|[r, g, b]| json!([r, g, b])),
            }))
        })
    }

    /// Drop an open archive handle.
    #[must_use]
    pub fn close_comic(&self, handle_id: u64) -> String {
        json_call(|| {
            let mut archives = self
                .archives
                .lock()
                .map_err(|_| "archive registry lock poisoned".to_owned())?;
            archives.remove(&handle_id);
            Ok(json!({}))
        })
    }

    /// Mark a library comic finished.
    #[must_use]
    pub fn mark_read(&self, paths: &LibraryPaths, comic_id: i64) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library.mark_read(comic_id).map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Reset a library comic to unread.
    #[must_use]
    pub fn mark_unread(&self, paths: &LibraryPaths, comic_id: i64) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library
                .mark_unread(comic_id)
                .map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Persist library reading progress.
    #[must_use]
    pub fn save_progress(
        &self,
        paths: &LibraryPaths,
        comic_id: i64,
        current_page: u32,
        page_count: u32,
    ) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library
                .update_progress(comic_id, current_page, page_count)
                .map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Copy comic files into `target_rel_folder`.
    #[must_use]
    pub fn add_files(
        &self,
        paths: &LibraryPaths,
        target_rel_folder: &str,
        sources_json: &str,
    ) -> String {
        json_call(|| {
            let sources = parse_sources(sources_json)?;
            let library = open_library(paths)?;
            library
                .add_files(target_rel_folder, &sources)
                .map_err(|err| err.to_string())?;
            library.scan().map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Create a folder under `parent_rel_folder`.
    #[must_use]
    pub fn create_folder(
        &self,
        paths: &LibraryPaths,
        parent_rel_folder: &str,
        name: &str,
    ) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library
                .create_folder(parent_rel_folder, name)
                .map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Move a file or folder into `dst_rel_folder`.
    #[must_use]
    pub fn move_item(
        &self,
        paths: &LibraryPaths,
        src_rel_path: &str,
        dst_rel_folder: &str,
    ) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library
                .move_item(src_rel_path, dst_rel_folder)
                .map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Rename a comic's title while preserving its file extension.
    #[must_use]
    pub fn rename_comic(
        &self,
        paths: &LibraryPaths,
        src_rel_path: &str,
        new_title: &str,
    ) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library
                .rename_comic(src_rel_path, new_title)
                .map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    /// Remove a library item (Trash on desktop, unlink on Android).
    #[must_use]
    pub fn remove_item(&self, paths: &LibraryPaths, rel_path: &str) -> String {
        json_call(|| {
            let library = open_library(paths)?;
            library
                .remove_item(rel_path)
                .map_err(|err| err.to_string())?;
            Ok(json!({}))
        })
    }

    fn insert_archive(&self, archive: Arc<ComicArchive>) -> Result<u64, String> {
        let mut next = self
            .next_handle
            .lock()
            .map_err(|_| "handle counter lock poisoned".to_owned())?;
        let handle_id = *next;
        *next = next.saturating_add(1);
        let mut archives = self
            .archives
            .lock()
            .map_err(|_| "archive registry lock poisoned".to_owned())?;
        archives.insert(handle_id, archive);
        Ok(handle_id)
    }

    fn archive(&self, handle_id: u64) -> Result<Arc<ComicArchive>, String> {
        let archives = self
            .archives
            .lock()
            .map_err(|_| "archive registry lock poisoned".to_owned())?;
        archives
            .get(&handle_id)
            .cloned()
            .ok_or_else(|| format!("unknown comic handle {handle_id}"))
    }
}

/// Maximum total size of rendered page JPEGs kept in `cache/pages` (128 MiB).
const PAGE_CACHE_MAX_BYTES: u64 = 128 * 1024 * 1024;
/// Target size after pruning oldest cached pages (96 MiB).
const PAGE_CACHE_TARGET_BYTES: u64 = 96 * 1024 * 1024;

/// Evict oldest cached JPEG pages when `pages_dir` exceeds [`PAGE_CACHE_MAX_BYTES`].
fn prune_page_cache(pages_dir: &Path, keep_path: &Path) {
    let Ok(entries) = fs::read_dir(pages_dir) else {
        return;
    };
    let mut files = Vec::new();
    let mut total_bytes: u64 = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path == keep_path {
            if let Ok(meta) = entry.metadata() {
                total_bytes = total_bytes.saturating_add(meta.len());
            }
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let len = meta.len();
        total_bytes = total_bytes.saturating_add(len);
        let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        files.push((modified, len, path));
    }
    if total_bytes <= PAGE_CACHE_MAX_BYTES {
        return;
    }
    files.sort_by_key(|(modified, _, _)| *modified);
    for (_, len, path) in files {
        if total_bytes <= PAGE_CACHE_TARGET_BYTES {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total_bytes = total_bytes.saturating_sub(len);
        }
    }
}

fn json_call(op: impl FnOnce() -> Result<Value, String>) -> String {
    match catch_unwind(AssertUnwindSafe(op)) {
        Ok(Ok(mut value)) => {
            if let Some(map) = value.as_object_mut() {
                map.insert("ok".to_owned(), Value::Bool(true));
                map.entry("error".to_owned()).or_insert(Value::Null);
            }
            value.to_string()
        }
        Ok(Err(error)) => json!({ "ok": false, "error": error }).to_string(),
        Err(_) => json!({ "ok": false, "error": "native panic" }).to_string(),
    }
}

fn open_library(paths: &LibraryPaths) -> Result<Library, String> {
    fs::create_dir_all(&paths.data_dir).map_err(|err| err.to_string())?;
    fs::create_dir_all(&paths.cache_dir).map_err(|err| err.to_string())?;
    let config = LibraryConfig {
        root_dir: paths.root_dir.clone(),
        db_path: paths.data_dir.join("library.db"),
        thumbs_dir: paths.cache_dir.join("thumbs"),
    };
    Library::open(config).map_err(|err| err.to_string())
}

fn parse_settings(settings_json: &str) -> Result<ImageProcessingSettings, String> {
    let trimmed = settings_json.trim();
    if trimmed.is_empty() {
        return Ok(ImageProcessingSettings::default());
    }
    serde_json::from_str(trimmed).map_err(|err| format!("invalid settings JSON: {err}"))
}

fn parse_sources(sources_json: &str) -> Result<Vec<PathBuf>, String> {
    let value: Value =
        serde_json::from_str(sources_json).map_err(|err| format!("invalid sources JSON: {err}"))?;
    let array = value
        .as_array()
        .ok_or_else(|| "sources JSON must be an array of paths".to_owned())?;
    let mut sources = Vec::with_capacity(array.len());
    for item in array {
        let path = item
            .as_str()
            .ok_or_else(|| "each source path must be a string".to_owned())?;
        sources.push(PathBuf::from(path));
    }
    Ok(sources)
}

fn write_jpeg_atomic(dest: &Path, rgba: &[u8], width: u32, height: u32) -> Result<(), String> {
    let expected = usize::try_from(width)
        .ok()
        .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| "page dimensions overflow".to_owned())?;
    if rgba.len() != expected {
        return Err("RGBA buffer size mismatch".to_owned());
    }
    let image = RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "could not wrap processed pixels".to_owned())?;
    let rgb = image::DynamicImage::ImageRgba8(image).to_rgb8();
    let tmp = dest.with_extension("jpg.tmp");
    {
        let file = File::create(&tmp).map_err(|err| err.to_string())?;
        let mut writer = BufWriter::new(file);
        let encoder = JpegEncoder::new_with_quality(&mut writer, 90);
        encoder
            .write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )
            .map_err(|err| err.to_string())?;
    }
    if dest.exists() {
        fs::remove_file(dest).map_err(|err| err.to_string())?;
    }
    fs::rename(&tmp, dest).map_err(|err| err.to_string())?;
    Ok(())
}

fn comic_json(comic: &ComicRecord) -> Value {
    json!({
        "id": comic.id,
        "relPath": comic.rel_path,
        "title": comic.title,
        "format": comic.format,
        "fileSize": comic.file_size,
        "modifiedAt": comic.modified_at,
        "fingerprint": comic.fingerprint,
        "pageCount": comic.page_count,
        "currentPage": comic.current_page,
        "status": status_str(comic.status),
        "lastReadAt": comic.last_read_at,
        "addedAt": comic.added_at,
        "series": comic.series,
        "issueNumber": comic.issue_number,
        "writer": comic.writer,
        "year": comic.year,
    })
}

fn folder_json(folder: &FolderSummary) -> Value {
    json!({
        "relPath": folder.rel_path,
        "name": folder.name,
        "itemCount": folder.item_count,
        "coverComicId": folder.cover_comic_id,
        "coverRelPath": folder.cover_rel_path,
        "coverFingerprint": folder.cover_fingerprint,
        "coverModifiedAt": folder.cover_modified_at,
    })
}

fn node_json(node: &LibraryNode) -> Value {
    match node {
        LibraryNode::Folder(folder) => {
            let mut value = folder_json(folder);
            if let Some(map) = value.as_object_mut() {
                map.insert("type".to_owned(), json!("folder"));
            }
            value
        }
        LibraryNode::Comic(comic) => {
            let mut value = comic_json(comic);
            if let Some(map) = value.as_object_mut() {
                map.insert("type".to_owned(), json!("comic"));
            }
            value
        }
    }
}

fn status_str(status: ReadStatus) -> &'static str {
    match status {
        ReadStatus::Unread => "unread",
        ReadStatus::Reading => "reading",
        ReadStatus::Finished => "finished",
    }
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/archive")
            .join(name)
    }

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "pelta-mobile-ffi-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn paths_for(root: &Path) -> LibraryPaths {
        LibraryPaths {
            root_dir: root.to_path_buf(),
            data_dir: root.join(".data"),
            cache_dir: root.join(".cache"),
        }
    }

    fn parse(json: &str) -> Value {
        serde_json::from_str(json).expect("json")
    }

    #[test]
    fn open_render_scan_list_progress_and_errors() {
        let root = temp_dir("flow");
        fs::copy(fixture("tiny.cbz"), root.join("tiny.cbz")).expect("copy fixture");
        fs::create_dir_all(root.join("series")).expect("series");
        fs::copy(fixture("tiny.cbt"), root.join("series").join("issue.cbt")).expect("copy nested");

        let engine = MobileEngine::new();
        let paths = paths_for(&root);

        let scan = parse(&engine.scan_library(&paths));
        assert_eq!(scan["ok"], true, "{scan}");
        assert_eq!(scan["comics"].as_array().map(Vec::len), Some(2), "{scan}");
        assert_eq!(scan["folders"].as_array().map(Vec::len), Some(1), "{scan}");

        let listed = parse(&engine.list_folder(&paths, ""));
        assert_eq!(listed["ok"], true, "{listed}");
        assert!(listed["nodes"]
            .as_array()
            .is_some_and(|nodes| !nodes.is_empty()));
        assert!(listed["continueReading"].as_array().is_some());

        let comic_id = scan["comics"]
            .as_array()
            .and_then(|comics| {
                comics
                    .iter()
                    .find(|comic| comic["title"] == "tiny")
                    .and_then(|comic| comic["id"].as_i64())
            })
            .expect("tiny comic id");

        let opened = parse(&engine.open_comic(root.join("tiny.cbz").to_str().expect("utf8")));
        assert_eq!(opened["ok"], true, "{opened}");
        let handle = opened["handleId"].as_u64().expect("handle");
        let page_count = opened["pageCount"].as_u64().expect("page count");
        assert!(page_count >= 1, "{opened}");

        let progress = parse(&engine.save_progress(
            &paths,
            comic_id,
            0,
            u32::try_from(page_count).expect("page count fits u32"),
        ));
        assert_eq!(progress["ok"], true, "{progress}");
        let after = parse(&engine.search_comics(&paths, "tiny"));
        assert_eq!(after["ok"], true, "{after}");
        let saved = after["comics"]
            .as_array()
            .and_then(|comics| comics.iter().find(|comic| comic["id"] == comic_id))
            .expect("saved comic");
        assert_eq!(saved["currentPage"], 0, "{saved}");
        let expected_status = if page_count == 1 {
            "finished"
        } else {
            "reading"
        };
        assert_eq!(saved["status"], expected_status, "{saved}");

        let rendered = parse(&engine.render_page(&RenderRequest {
            handle_id: handle,
            page_index: 0,
            target_w: 80,
            target_h: 120,
            settings_json: String::new(),
            cache_dir: paths.cache_dir.clone(),
        }));
        assert_eq!(rendered["ok"], true, "{rendered}");
        let jpeg_path = PathBuf::from(rendered["path"].as_str().expect("path"));
        let bytes = fs::read(&jpeg_path).expect("jpeg");
        assert!(bytes.starts_with(&[0xFF, 0xD8, 0xFF]), "JPEG SOI");
        assert!(rendered["width"].as_u64().is_some_and(|w| w > 0));
        assert!(rendered["height"].as_u64().is_some_and(|h| h > 0));
        assert!(rendered["naturalWidth"].as_u64().is_some_and(|w| w > 0));
        assert!(rendered.get("matteRgb").is_some(), "{rendered}");

        let closed = parse(&engine.close_comic(handle));
        assert_eq!(closed["ok"], true, "{closed}");

        let missing = parse(&engine.open_comic("/no/such/comic.cbz"));
        assert_eq!(missing["ok"], false, "{missing}");
        assert!(missing["error"].as_str().is_some_and(|err| !err.is_empty()));

        let bad_handle = parse(&engine.render_page(&RenderRequest {
            handle_id: 999,
            page_index: 0,
            target_w: 10,
            target_h: 10,
            settings_json: String::new(),
            cache_dir: paths.cache_dir.clone(),
        }));
        assert_eq!(bad_handle["ok"], false, "{bad_handle}");

        let marked = parse(&engine.mark_read(&paths, comic_id));
        assert_eq!(marked["ok"], true, "{marked}");
        let after_read = parse(&engine.search_comics(&paths, "tiny"));
        let finished = after_read["comics"]
            .as_array()
            .and_then(|comics| comics.iter().find(|comic| comic["id"] == comic_id))
            .expect("finished comic");
        assert_eq!(finished["status"], "finished", "{finished}");

        let unmarked = parse(&engine.mark_unread(&paths, comic_id));
        assert_eq!(unmarked["ok"], true, "{unmarked}");
        let after_unread = parse(&engine.search_comics(&paths, "tiny"));
        let unread = after_unread["comics"]
            .as_array()
            .and_then(|comics| comics.iter().find(|comic| comic["id"] == comic_id))
            .expect("unread comic");
        assert_eq!(unread["status"], "unread", "{unread}");
        assert_eq!(unread["currentPage"], 0, "{unread}");

        let thumb = parse(&engine.ensure_thumb(&paths, comic_id));
        assert_eq!(thumb["ok"], true, "{thumb}");
        assert!(PathBuf::from(thumb["path"].as_str().expect("thumb path")).is_file());

        let _ = fs::remove_dir_all(&root);
    }
}
