//! Headless comic library: SQLite progress, folder stacks, JPEG thumbs, file ops.
//!
//! The library is UI-agnostic. Callers scan a root folder, list navigable
//! stacks, persist reading progress, and add / move / trash files without
//! touching a GUI toolkit.

mod db;
mod ops;
mod scanner;
mod thumbs;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use directories::ProjectDirs;

pub use db::{ComicRecord, FolderSummary, StandaloneProgress};
pub use ops::{add_files, create_folder, remove_item};
pub use scanner::{compute_fingerprint, is_supported_comic};
pub use thumbs::{thumb_cache_key, ThumbnailCache, THUMB_MAX_WIDTH};

use db::LibraryDb;
use ops::{move_path, rename_comic_file, rename_folder_dir, resolve_under_root};
use scanner::scan_root;

/// Failure while opening the library, scanning, or changing files.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LibraryError {
    /// Filesystem error.
    #[error("library I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// SQLite error.
    #[error("library database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Archive open or page read failed while building a thumbnail.
    #[error(transparent)]
    Archive(#[from] crate::archive::ArchiveError),
    /// Page decode failed while building a thumbnail.
    #[error(transparent)]
    Process(#[from] crate::image_proc::ProcessError),
    /// JPEG encode failed while building a thumbnail.
    #[error("thumbnail encode error: {0}")]
    Image(#[from] image::ImageError),
    /// Relative path escaped the library root.
    #[error("path is outside the library root: {0}")]
    PathTraversal(String),
    /// Folder or file name was empty or contained a separator.
    #[error("invalid name: {0}")]
    InvalidName(String),
    /// Requested comic, folder, or file was not found.
    #[error("not found: {0}")]
    NotFound(PathBuf),
    /// System Trash rejected the delete. The file is left in place.
    #[error("could not move to Trash: {0}")]
    TrashFailed(String),
    /// Database schema is newer than this build understands.
    #[error("unsupported library schema version {0}")]
    UnsupportedSchema(i32),
    /// Platform data or cache directory could not be resolved.
    #[error("could not resolve platform project directories")]
    NoProjectDirs,
    /// Internal lock was poisoned.
    #[error("library lock poisoned")]
    LockPoisoned,
    /// Integer conversion overflowed SQLite storage.
    #[error("value out of range for library storage")]
    OutOfRange,
}

/// Paths for the library root, SQLite file, and thumbnail cache.
#[derive(Debug, Clone)]
pub struct LibraryConfig {
    /// Folder that holds the user's comics.
    pub root_dir: PathBuf,
    /// SQLite database path.
    pub db_path: PathBuf,
    /// Directory for JPEG cover thumbnails.
    pub thumbs_dir: PathBuf,
}

impl LibraryConfig {
    /// Platform defaults: data dir `library.db`, cache dir `thumbs`.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError::NoProjectDirs`] when the home directory cannot
    /// be resolved.
    pub fn new(root_dir: impl Into<PathBuf>) -> Result<Self, LibraryError> {
        let dirs = ProjectDirs::from("", "", "pelta").ok_or(LibraryError::NoProjectDirs)?;
        Ok(Self {
            root_dir: root_dir.into(),
            db_path: dirs.data_dir().join("library.db"),
            thumbs_dir: dirs.cache_dir().join("thumbs"),
        })
    }
}

/// One entry in a folder listing: a nested stack or a loose comic.
#[derive(Debug, Clone)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Folder and Comic are the complete library node set"
)]
pub enum LibraryNode {
    /// Direct child folder shown as a stack.
    Folder(FolderSummary),
    /// Direct child comic file.
    Comic(ComicRecord),
}

/// Reading state stored for a comic or standalone file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Unread, Reading, and Finished are the complete status set"
)]
pub enum ReadStatus {
    /// Never opened, or reset to the start.
    #[default]
    Unread,
    /// Opened and not yet on the last page.
    Reading,
    /// Current page is the last page.
    Finished,
}

impl ReadStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Unread => "unread",
            Self::Reading => "reading",
            Self::Finished => "finished",
        }
    }

    pub(crate) fn parse(value: &str) -> Self {
        match value {
            "reading" => Self::Reading,
            "finished" => Self::Finished,
            _ => Self::Unread,
        }
    }

    pub(crate) fn from_progress(current_page: u32, page_count: Option<u32>) -> Self {
        match page_count {
            Some(count) if count > 0 && current_page.saturating_add(1) >= count => Self::Finished,
            _ => Self::Reading,
        }
    }
}

/// Sort order for folder listings and search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[expect(
    clippy::exhaustive_enums,
    reason = "the five library sorts are the complete set"
)]
pub enum LibrarySort {
    /// Most recently read, then most recently added.
    #[default]
    Recent,
    /// Title A to Z.
    TitleAsc,
    /// Title Z to A.
    TitleDesc,
    /// Currently reading first.
    InProgress,
    /// Unread titles first.
    UnreadFirst,
}

/// Optional constraints applied when listing or searching comics.
#[derive(Debug, Clone, Default)]
pub struct LibraryFilter {
    /// Keep only comics with this status.
    pub status: Option<ReadStatus>,
    /// Case-insensitive substring match on title or relative path.
    pub query: Option<String>,
}

/// Counts from one library scan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScanSummary {
    /// Comic files discovered on disk.
    pub comics_found: usize,
    /// New rows inserted.
    pub added: usize,
    /// Existing rows whose metadata changed.
    pub updated: usize,
    /// Rows rematched by fingerprint after a move or rename.
    pub rematched: usize,
    /// Rows dropped because the file disappeared.
    pub removed: usize,
    /// Entries skipped (permission errors, unreadable metadata).
    pub skipped: usize,
}

/// Serialized SQLite store plus JPEG thumbnail cache.
#[derive(Debug)]
pub struct Library {
    config: LibraryConfig,
    db: Mutex<LibraryDb>,
    thumbs: ThumbnailCache,
}

impl Library {
    /// Open (or create) the library database and thumbnail directory.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the database cannot be opened or migrated,
    /// or the thumbnail directory cannot be created.
    pub fn open(config: LibraryConfig) -> Result<Self, LibraryError> {
        if let Some(parent) = config.db_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::create_dir_all(&config.root_dir)?;
        let db = LibraryDb::open(&config.db_path)?;
        let thumbs = ThumbnailCache::new(config.thumbs_dir.clone())?;
        Ok(Self {
            config,
            db: Mutex::new(db),
            thumbs,
        })
    }

    /// Library paths.
    #[must_use]
    pub fn config(&self) -> &LibraryConfig {
        &self.config
    }

    /// Walk `root_dir` and reconcile the SQLite store.
    ///
    /// Warm scans reuse `(rel_path, file_size, modified_at)` and skip hashing.
    /// Moved files rematch by fingerprint and keep reading progress.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the root cannot be read or the database
    /// update fails. Permission errors on individual entries are skipped.
    pub fn scan(&self) -> Result<ScanSummary, LibraryError> {
        let scanned = scan_root(&self.config.root_dir)?;
        let skipped = scanned.skipped;
        let comics_found = scanned.comics.len();
        let mut db = self.lock_db()?;
        let mut summary = db.upsert_scanned_comics(&self.config.root_dir, scanned.comics)?;
        summary.comics_found = comics_found;
        summary.skipped = skipped;
        Ok(summary)
    }

    /// Direct children of `folder_rel_path` (`""` is the library root).
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the folder path is invalid or the query fails.
    pub fn list_nodes_in_folder(
        &self,
        folder_rel_path: &str,
        filter: &LibraryFilter,
        sort: LibrarySort,
    ) -> Result<Vec<LibraryNode>, LibraryError> {
        let folder = ops::normalize_rel_path(folder_rel_path)?;
        self.lock_db()?.list_nodes_in_folder(&folder, filter, sort)
    }

    /// Comics whose title, series, or writer contains `query`.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the query fails.
    pub fn search_comics(
        &self,
        query: &str,
        sort: LibrarySort,
    ) -> Result<Vec<ComicRecord>, LibraryError> {
        self.lock_db()?.search_comics(query, sort)
    }

    /// Mark `comic_id` finished and park the cursor on the last page.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError::NotFound`] if the comic id is unknown.
    pub fn mark_read(&self, comic_id: i64) -> Result<(), LibraryError> {
        self.lock_db()?.mark_read(comic_id)
    }

    /// Reset `comic_id` to unread at page 0 and clear `last_read_at`.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError::NotFound`] if the comic id is unknown.
    pub fn mark_unread(&self, comic_id: i64) -> Result<(), LibraryError> {
        self.lock_db()?.mark_unread(comic_id)
    }

    /// Persist library reading progress for `comic_id`.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError::NotFound`] if the comic id is unknown.
    pub fn update_progress(
        &self,
        comic_id: i64,
        current_page: u32,
        page_count: u32,
    ) -> Result<(), LibraryError> {
        self.lock_db()?
            .update_progress(comic_id, current_page, page_count)
    }

    /// Persist progress for a file opened outside the library root.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the path cannot be canonicalized or saved.
    pub fn update_standalone_progress(
        &self,
        path: &Path,
        current_page: u32,
        page_count: u32,
    ) -> Result<(), LibraryError> {
        let canonical = canonicalize_existing(path)?;
        let title = canonical
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Comic")
            .to_owned();
        self.lock_db()?
            .update_standalone_progress(&canonical, &title, current_page, page_count)
    }

    /// Load standalone progress for `path`, if any.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the path cannot be canonicalized or queried.
    pub fn get_standalone_progress(
        &self,
        path: &Path,
    ) -> Result<Option<StandaloneProgress>, LibraryError> {
        let canonical = canonicalize_existing(path)?;
        self.lock_db()?.get_standalone_progress(&canonical)
    }

    /// Comics currently being read, newest first.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the query fails.
    pub fn continue_reading(&self, limit: usize) -> Result<Vec<ComicRecord>, LibraryError> {
        self.lock_db()?.continue_reading(limit)
    }

    /// Comic row by id.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the query fails.
    pub fn get_comic(&self, comic_id: i64) -> Result<Option<ComicRecord>, LibraryError> {
        self.lock_db()?.get_comic(comic_id)
    }

    /// Cached JPEG path for this comic, if the file is already on disk.
    #[must_use]
    pub fn get_cached_thumb(&self, comic: &ComicRecord) -> Option<PathBuf> {
        let key = thumb_cache_key(&comic.fingerprint, comic.modified_at);
        self.thumbs.get_cached_thumb(&key)
    }

    /// Return a cached cover JPEG, generating it from page 0 when missing.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the archive cannot be opened or the JPEG
    /// cannot be written.
    pub fn ensure_thumb(&self, comic: &ComicRecord) -> Result<PathBuf, LibraryError> {
        let key = thumb_cache_key(&comic.fingerprint, comic.modified_at);
        let path = resolve_under_root(&self.config.root_dir, &comic.rel_path)?;
        self.thumbs.ensure_thumb(&path, &key)
    }

    /// Delete every cached thumbnail. Used by Settings.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the cache directory cannot be cleared.
    pub fn clear_thumb_cache(&self) -> Result<(), LibraryError> {
        self.thumbs.clear_cache()
    }

    /// Copy comic files into `target_rel_folder`. Sources are never modified.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] on path traversal, I/O failure, or a missing source.
    pub fn add_files(
        &self,
        target_rel_folder: &str,
        sources: &[PathBuf],
    ) -> Result<Vec<PathBuf>, LibraryError> {
        add_files(&self.config.root_dir, target_rel_folder, sources)
    }

    /// Create a folder under `parent_rel_folder`.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the name is invalid or the path escapes the root.
    pub fn create_folder(
        &self,
        parent_rel_folder: &str,
        name: &str,
    ) -> Result<PathBuf, LibraryError> {
        create_folder(&self.config.root_dir, parent_rel_folder, name)
    }

    /// Move a file or folder into `dst_rel_folder` and update stored paths.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] on path traversal, collision with a folder, or I/O.
    pub fn move_item(
        &self,
        src_rel_path: &str,
        dst_rel_folder: &str,
    ) -> Result<PathBuf, LibraryError> {
        let (new_rel, dest) = move_path(&self.config.root_dir, src_rel_path, dst_rel_folder)?;
        let src = ops::normalize_rel_path(src_rel_path)?;
        self.lock_db()?.rewrite_rel_paths(&src, &new_rel)?;
        Ok(dest)
    }

    /// Rename a comic file's title while preserving its extension and progress.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if `new_title` is invalid, the file is missing,
    /// or the rename/database update fails.
    pub fn rename_comic(
        &self,
        src_rel_path: &str,
        new_title: &str,
    ) -> Result<PathBuf, LibraryError> {
        let (new_rel, dest) = rename_comic_file(&self.config.root_dir, src_rel_path, new_title)?;
        let src = ops::normalize_rel_path(src_rel_path)?;
        if new_rel != src {
            self.lock_db()?.rewrite_rel_paths(&src, &new_rel)?;
        }
        Ok(dest)
    }

    /// Rename a folder without overwriting existing files/folders and update stored DB paths.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if `new_name` is invalid, the folder is missing,
    /// the destination already exists, or the rename/database update fails.
    pub fn rename_folder(
        &self,
        src_rel_path: &str,
        new_name: &str,
    ) -> Result<PathBuf, LibraryError> {
        let (new_rel, dest) = rename_folder_dir(&self.config.root_dir, src_rel_path, new_name)?;
        let src = ops::normalize_rel_path(src_rel_path)?;
        if new_rel != src {
            self.lock_db()?.rewrite_rel_paths(&src, &new_rel)?;
        }
        Ok(dest)
    }

    /// Send a file or folder to the system Trash and drop matching DB rows.
    ///
    /// On Trash failure the path is left untouched.
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError::TrashFailed`] if the platform Trash rejects the
    /// delete, or another [`LibraryError`] on path / database failure.
    pub fn remove_item(&self, rel_path: &str) -> Result<(), LibraryError> {
        remove_item(&self.config.root_dir, rel_path)?;
        let rel = ops::normalize_rel_path(rel_path)?;
        self.lock_db()?.delete_rel_path(&rel)?;
        Ok(())
    }

    /// Schema `user_version` (2 after a successful open).
    ///
    /// # Errors
    ///
    /// Returns [`LibraryError`] if the pragma cannot be read.
    pub fn schema_version(&self) -> Result<i32, LibraryError> {
        self.lock_db()?.schema_version()
    }

    fn lock_db(&self) -> Result<std::sync::MutexGuard<'_, LibraryDb>, LibraryError> {
        self.db.lock().map_err(|_| LibraryError::LockPoisoned)
    }
}

fn canonicalize_existing(path: &Path) -> Result<PathBuf, LibraryError> {
    if !path.exists() {
        return Err(LibraryError::NotFound(path.to_path_buf()));
    }
    Ok(path.canonicalize()?)
}

/// Status derived from page position. Used by progress writers.
#[must_use]
pub fn status_from_progress(current_page: u32, page_count: u32) -> ReadStatus {
    ReadStatus::from_progress(current_page, Some(page_count))
}

#[cfg(test)]
mod tests;
