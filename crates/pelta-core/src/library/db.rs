//! SQLite WAL store for library comics and standalone reading progress.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

use super::scanner::{compute_fingerprint, ScannedComic};
use super::{LibraryError, LibraryFilter, LibrarySort, ReadStatus, ScanSummary};

const SCHEMA_VERSION: i32 = 2;

const COMIC_COLUMNS: &str = "id, rel_path, title, format, file_size, modified_at, fingerprint, page_count, current_page, status, last_read_at, added_at, series, issue_number, writer, year";

/// One indexed comic in the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComicRecord {
    /// Stable SQLite primary key. Survives moves and renames.
    pub id: i64,
    /// Path relative to the library root, using `/` separators.
    pub rel_path: String,
    /// Display title, from the file stem.
    pub title: String,
    /// Lowercase extension without the dot (`cbz`, `cbr`, …).
    pub format: String,
    /// File size in bytes.
    pub file_size: u64,
    /// Modification time as Unix milliseconds.
    pub modified_at: i64,
    /// Partial-file BLAKE3 fingerprint.
    pub fingerprint: String,
    /// Page count once the archive has been opened.
    pub page_count: Option<u32>,
    /// Last saved 0-based page.
    pub current_page: u32,
    /// Unread, reading, or finished.
    pub status: ReadStatus,
    /// Last progress write as Unix milliseconds.
    pub last_read_at: Option<i64>,
    /// First time this comic was indexed, Unix milliseconds.
    pub added_at: i64,
    /// Series name from `ComicInfo.xml`, if present.
    pub series: Option<String>,
    /// Issue number from `ComicInfo.xml`, if present.
    pub issue_number: Option<String>,
    /// Writer credit from `ComicInfo.xml`, if present.
    pub writer: Option<String>,
    /// Publication year from `ComicInfo.xml`, if present.
    pub year: Option<i32>,
}

#[derive(Debug, Default)]
struct ComicInfoCols {
    series: Option<String>,
    issue_number: Option<String>,
    writer: Option<String>,
    year: Option<i32>,
}

/// Direct child folder shown as a stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderSummary {
    /// Path relative to the library root, using `/` separators.
    pub rel_path: String,
    /// Folder name.
    pub name: String,
    /// Comics nested anywhere under this folder.
    pub item_count: u32,
    /// First comic used for the stack cover, if any.
    pub cover_comic_id: Option<i64>,
    /// Relative path of the cover comic.
    pub cover_rel_path: Option<String>,
    /// Fingerprint of the cover comic.
    pub cover_fingerprint: Option<String>,
    /// Modification time of the cover comic, Unix milliseconds.
    pub cover_modified_at: Option<i64>,
}

/// Progress for a file opened outside the library root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandaloneProgress {
    /// Canonical absolute path.
    pub canonical_path: String,
    /// Display title.
    pub title: String,
    /// Page count once known.
    pub page_count: Option<u32>,
    /// Last saved 0-based page.
    pub current_page: u32,
    /// Unread, reading, or finished.
    pub status: ReadStatus,
    /// Last progress write as Unix milliseconds.
    pub last_read_at: i64,
}

#[derive(Debug)]
pub(crate) struct LibraryDb {
    conn: Connection,
}

impl LibraryDb {
    pub(crate) fn open(path: &Path) -> Result<Self, LibraryError> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_millis(5000))?;
        conn.pragma_update(None, "busy_timeout", 5000)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&conn)?;
        Ok(Self { conn })
    }

    pub(crate) fn schema_version(&self) -> Result<i32, LibraryError> {
        let version = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        Ok(version)
    }

    pub(crate) fn upsert_scanned_comics(
        &mut self,
        _root_dir: &Path,
        scanned: Vec<ScannedComic>,
    ) -> Result<ScanSummary, LibraryError> {
        let existing = self.load_all_comics()?;
        let mut by_path: HashMap<String, ComicRecord> = existing
            .iter()
            .map(|row| (row.rel_path.clone(), row.clone()))
            .collect();
        let mut unmatched: HashMap<i64, ComicRecord> =
            existing.into_iter().map(|row| (row.id, row)).collect();

        let mut summary = ScanSummary::default();
        let mut keep_ids = HashSet::new();
        let now = now_millis()?;

        let tx = self.conn.transaction()?;

        for comic in scanned {
            if let Some(row) = by_path.get(&comic.rel_path) {
                if row.file_size == comic.file_size && row.modified_at == comic.modified_at {
                    keep_ids.insert(row.id);
                    unmatched.remove(&row.id);
                    continue;
                }
            }

            let fingerprint = compute_fingerprint(&comic.abs_path, comic.file_size)?;
            let file_size_i = u64_to_i64(comic.file_size)?;
            let meta = comic_info_cols(&comic.abs_path);

            if let Some(row) = by_path.get(&comic.rel_path).cloned() {
                tx.execute(
                    "UPDATE comics SET title = ?1, format = ?2, file_size = ?3, modified_at = ?4, fingerprint = ?5, series = ?6, issue_number = ?7, writer = ?8, year = ?9 WHERE id = ?10",
                    params![
                        comic.title,
                        comic.format,
                        file_size_i,
                        comic.modified_at,
                        fingerprint,
                        meta.series,
                        meta.issue_number,
                        meta.writer,
                        meta.year,
                        row.id
                    ],
                )?;
                keep_ids.insert(row.id);
                unmatched.remove(&row.id);
                summary.updated = summary.updated.saturating_add(1);
                continue;
            }

            if let Some(row) = find_fingerprint_match(&unmatched, &fingerprint) {
                tx.execute(
                    "UPDATE comics SET rel_path = ?1, title = ?2, format = ?3, file_size = ?4, modified_at = ?5, fingerprint = ?6 WHERE id = ?7",
                    params![
                        comic.rel_path,
                        comic.title,
                        comic.format,
                        file_size_i,
                        comic.modified_at,
                        fingerprint,
                        row.id
                    ],
                )?;
                keep_ids.insert(row.id);
                unmatched.remove(&row.id);
                by_path.remove(&row.rel_path);
                by_path.insert(comic.rel_path.clone(), row);
                summary.rematched = summary.rematched.saturating_add(1);
                continue;
            }

            tx.execute(
                "INSERT INTO comics (rel_path, title, format, file_size, modified_at, fingerprint, page_count, current_page, status, last_read_at, added_at, series, issue_number, writer, year)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, 0, 'unread', NULL, ?7, ?8, ?9, ?10, ?11)",
                params![
                    comic.rel_path,
                    comic.title,
                    comic.format,
                    file_size_i,
                    comic.modified_at,
                    fingerprint,
                    now,
                    meta.series,
                    meta.issue_number,
                    meta.writer,
                    meta.year
                ],
            )?;
            summary.added = summary.added.saturating_add(1);
        }

        for id in unmatched.keys() {
            if keep_ids.contains(id) {
                continue;
            }
            tx.execute("DELETE FROM comics WHERE id = ?1", params![id])?;
            summary.removed = summary.removed.saturating_add(1);
        }

        tx.commit()?;
        Ok(summary)
    }

    pub(crate) fn list_nodes_in_folder(
        &self,
        folder_rel_path: &str,
        filter: &LibraryFilter,
        sort: LibrarySort,
    ) -> Result<Vec<super::LibraryNode>, LibraryError> {
        let comics = self.load_all_comics()?;
        let prefix = folder_prefix(folder_rel_path);

        let mut folders: HashMap<String, Vec<&ComicRecord>> = HashMap::new();
        let mut loose = Vec::new();

        for comic in &comics {
            let Some(rest) = strip_folder_prefix(&comic.rel_path, folder_rel_path) else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            if let Some((child, _)) = rest.split_once('/') {
                folders.entry(child.to_owned()).or_default().push(comic);
            } else if comic_matches(comic, filter) {
                loose.push(comic.clone());
            }
        }

        let mut nodes = Vec::new();
        let mut folder_names: Vec<String> = folders.keys().cloned().collect();
        folder_names.sort();
        for name in folder_names {
            let children = folders.get(&name).map_or(&[][..], Vec::as_slice);
            if children.is_empty() {
                continue;
            }
            if (filter.status.is_some() || filter.query.is_some())
                && !children.iter().any(|comic| comic_matches(comic, filter))
            {
                continue;
            }
            let rel_path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}{name}")
            };
            let cover = first_cover(children);
            nodes.push(super::LibraryNode::Folder(FolderSummary {
                rel_path,
                name,
                item_count: u32::try_from(children.len()).unwrap_or(u32::MAX),
                cover_comic_id: cover.map(|c| c.id),
                cover_rel_path: cover.map(|c| c.rel_path.clone()),
                cover_fingerprint: cover.map(|c| c.fingerprint.clone()),
                cover_modified_at: cover.map(|c| c.modified_at),
            }));
        }

        sort_comics(&mut loose, sort);
        for comic in loose {
            nodes.push(super::LibraryNode::Comic(comic));
        }
        Ok(nodes)
    }

    pub(crate) fn search_comics(
        &self,
        query: &str,
        sort: LibrarySort,
    ) -> Result<Vec<ComicRecord>, LibraryError> {
        let needle = query.trim();
        let mut comics = if needle.is_empty() {
            self.load_all_comics()?
        } else {
            let pattern = like_contains(needle);
            let sql = format!(
                "SELECT {COMIC_COLUMNS} FROM comics
                 WHERE title LIKE ?1 ESCAPE '\\'
                    OR IFNULL(series, '') LIKE ?1 ESCAPE '\\'
                    OR IFNULL(writer, '') LIKE ?1 ESCAPE '\\'"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![pattern], comic_from_row)?;
            let mut found = Vec::new();
            for row in rows {
                found.push(row?);
            }
            found
        };
        sort_comics(&mut comics, sort);
        Ok(comics)
    }

    pub(crate) fn update_progress(
        &self,
        comic_id: i64,
        current_page: u32,
        page_count: u32,
    ) -> Result<(), LibraryError> {
        let status = ReadStatus::from_progress(current_page, Some(page_count));
        let now = now_millis()?;
        let changed = self.conn.execute(
            "UPDATE comics SET current_page = ?1, page_count = ?2, status = ?3, last_read_at = ?4 WHERE id = ?5",
            params![
                i64::from(current_page),
                i64::from(page_count),
                status.as_str(),
                now,
                comic_id
            ],
        )?;
        if changed == 0 {
            return Err(LibraryError::NotFound(std::path::PathBuf::from(format!(
                "comic id {comic_id}"
            ))));
        }
        Ok(())
    }

    pub(crate) fn mark_read(&self, comic_id: i64) -> Result<(), LibraryError> {
        let comic = self.get_comic(comic_id)?.ok_or_else(|| {
            LibraryError::NotFound(std::path::PathBuf::from(format!("comic id {comic_id}")))
        })?;
        let last_page = comic.page_count.unwrap_or(0).saturating_sub(1);
        let changed = self.conn.execute(
            "UPDATE comics SET status = 'finished', current_page = ?1 WHERE id = ?2",
            params![i64::from(last_page), comic_id],
        )?;
        if changed == 0 {
            return Err(LibraryError::NotFound(std::path::PathBuf::from(format!(
                "comic id {comic_id}"
            ))));
        }
        Ok(())
    }

    pub(crate) fn mark_unread(&self, comic_id: i64) -> Result<(), LibraryError> {
        let changed = self.conn.execute(
            "UPDATE comics SET status = 'unread', current_page = 0, last_read_at = NULL WHERE id = ?1",
            params![comic_id],
        )?;
        if changed == 0 {
            return Err(LibraryError::NotFound(std::path::PathBuf::from(format!(
                "comic id {comic_id}"
            ))));
        }
        Ok(())
    }

    pub(crate) fn update_standalone_progress(
        &self,
        canonical_path: &Path,
        title: &str,
        current_page: u32,
        page_count: u32,
    ) -> Result<(), LibraryError> {
        let key = canonical_path.to_string_lossy();
        let status = ReadStatus::from_progress(current_page, Some(page_count));
        let now = now_millis()?;
        self.conn.execute(
            "INSERT INTO standalone_progress (canonical_path, title, page_count, current_page, status, last_read_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(canonical_path) DO UPDATE SET
                title = excluded.title,
                page_count = excluded.page_count,
                current_page = excluded.current_page,
                status = excluded.status,
                last_read_at = excluded.last_read_at",
            params![
                key.as_ref(),
                title,
                i64::from(page_count),
                i64::from(current_page),
                status.as_str(),
                now
            ],
        )?;
        Ok(())
    }

    pub(crate) fn get_standalone_progress(
        &self,
        canonical_path: &Path,
    ) -> Result<Option<StandaloneProgress>, LibraryError> {
        let key = canonical_path.to_string_lossy();
        let row = self
            .conn
            .query_row(
                "SELECT canonical_path, title, page_count, current_page, status, last_read_at
                 FROM standalone_progress WHERE canonical_path = ?1",
                params![key.as_ref()],
                |row| {
                    Ok(StandaloneProgress {
                        canonical_path: row.get(0)?,
                        title: row.get(1)?,
                        page_count: optional_u32(row.get::<_, Option<i64>>(2)?),
                        current_page: i64_to_u32(row.get(3)?),
                        status: ReadStatus::parse(&row.get::<_, String>(4)?),
                        last_read_at: row.get(5)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub(crate) fn continue_reading(&self, limit: usize) -> Result<Vec<ComicRecord>, LibraryError> {
        let mut comics: Vec<ComicRecord> = self
            .load_all_comics()?
            .into_iter()
            .filter(|comic| comic.status == ReadStatus::Reading)
            .collect();
        comics.sort_by_key(|comic| std::cmp::Reverse(comic.last_read_at));
        comics.truncate(limit);
        Ok(comics)
    }

    pub(crate) fn get_comic(&self, comic_id: i64) -> Result<Option<ComicRecord>, LibraryError> {
        let row = self
            .conn
            .query_row(
                &format!("SELECT {COMIC_COLUMNS} FROM comics WHERE id = ?1"),
                params![comic_id],
                comic_from_row,
            )
            .optional()?;
        Ok(row)
    }

    pub(crate) fn rewrite_rel_paths(
        &self,
        old_rel: &str,
        new_rel: &str,
    ) -> Result<(), LibraryError> {
        let comics = self.load_all_comics()?;
        let tx = self.conn.unchecked_transaction()?;
        for comic in comics {
            let updated = if comic.rel_path == old_rel {
                Some(new_rel.to_owned())
            } else {
                comic
                    .rel_path
                    .strip_prefix(&format!("{old_rel}/"))
                    .map(|rest| format!("{new_rel}/{rest}"))
            };
            if let Some(rel_path) = updated {
                let title = Path::new(&rel_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(comic.title.as_str())
                    .to_owned();
                tx.execute(
                    "UPDATE comics SET rel_path = ?1, title = ?2 WHERE id = ?3",
                    params![rel_path, title, comic.id],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn delete_rel_path(&self, rel_path: &str) -> Result<(), LibraryError> {
        self.conn.execute(
            "DELETE FROM comics WHERE rel_path = ?1 OR rel_path LIKE ?2",
            params![rel_path, format!("{rel_path}/%")],
        )?;
        Ok(())
    }

    fn load_all_comics(&self) -> Result<Vec<ComicRecord>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare(&format!("SELECT {COMIC_COLUMNS} FROM comics"))?;
        let rows = stmt.query_map([], comic_from_row)?;
        let mut comics = Vec::new();
        for row in rows {
            comics.push(row?);
        }
        Ok(comics)
    }
}

fn migrate(conn: &Connection) -> Result<(), LibraryError> {
    let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > SCHEMA_VERSION {
        return Err(LibraryError::UnsupportedSchema(version));
    }
    if version == SCHEMA_VERSION {
        return Ok(());
    }

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS comics (
            id INTEGER PRIMARY KEY,
            rel_path TEXT UNIQUE NOT NULL,
            title TEXT NOT NULL,
            format TEXT NOT NULL,
            file_size INTEGER NOT NULL,
            modified_at INTEGER NOT NULL,
            fingerprint TEXT NOT NULL,
            page_count INTEGER,
            current_page INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'unread',
            last_read_at INTEGER,
            added_at INTEGER NOT NULL,
            series TEXT,
            issue_number TEXT,
            writer TEXT,
            year INTEGER
        );
        CREATE TABLE IF NOT EXISTS standalone_progress (
            canonical_path TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            page_count INTEGER,
            current_page INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'unread',
            last_read_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_comics_fingerprint ON comics(fingerprint);
        CREATE INDEX IF NOT EXISTS idx_comics_status ON comics(status);
        ",
    )?;
    if version < 2 {
        migrate_v1_to_v2(conn)?;
    }
    conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

fn migrate_v1_to_v2(conn: &Connection) -> Result<(), LibraryError> {
    add_column_if_missing(conn, "series", "TEXT")?;
    add_column_if_missing(conn, "issue_number", "TEXT")?;
    add_column_if_missing(conn, "writer", "TEXT")?;
    add_column_if_missing(conn, "year", "INTEGER")?;
    Ok(())
}

fn add_column_if_missing(conn: &Connection, name: &str, decl: &str) -> Result<(), LibraryError> {
    if comic_column_exists(conn, name)? {
        return Ok(());
    }
    conn.execute(&format!("ALTER TABLE comics ADD COLUMN {name} {decl}"), [])?;
    Ok(())
}

fn comic_column_exists(conn: &Connection, name: &str) -> Result<bool, LibraryError> {
    let mut stmt = conn.prepare("PRAGMA table_info(comics)")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let column: String = row.get(1)?;
        if column == name {
            return Ok(true);
        }
    }
    Ok(false)
}

fn comic_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ComicRecord> {
    let file_size_i: i64 = row.get(4)?;
    Ok(ComicRecord {
        id: row.get(0)?,
        rel_path: row.get(1)?,
        title: row.get(2)?,
        format: row.get(3)?,
        file_size: i64_to_u64(file_size_i),
        modified_at: row.get(5)?,
        fingerprint: row.get(6)?,
        page_count: optional_u32(row.get(7)?),
        current_page: i64_to_u32(row.get(8)?),
        status: ReadStatus::parse(&row.get::<_, String>(9)?),
        last_read_at: row.get(10)?,
        added_at: row.get(11)?,
        series: row.get(12)?,
        issue_number: row.get(13)?,
        writer: row.get(14)?,
        year: row.get(15)?,
    })
}

fn comic_info_cols(path: &Path) -> ComicInfoCols {
    let Some(meta) = crate::ComicArchive::open(path)
        .ok()
        .and_then(|archive| archive.read_comic_info())
    else {
        return ComicInfoCols::default();
    };
    ComicInfoCols {
        series: meta.series,
        issue_number: meta.issue_number,
        writer: meta.writer,
        year: meta.year,
    }
}

fn like_contains(query: &str) -> String {
    let mut escaped = String::with_capacity(query.len() + 2);
    escaped.push('%');
    for ch in query.chars() {
        if matches!(ch, '%' | '_' | '\\') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    escaped
}

fn find_fingerprint_match(
    unmatched: &HashMap<i64, ComicRecord>,
    fingerprint: &str,
) -> Option<ComicRecord> {
    unmatched
        .values()
        .filter(|row| row.fingerprint == fingerprint)
        .min_by_key(|row| row.id)
        .cloned()
}

fn comic_matches(comic: &ComicRecord, filter: &LibraryFilter) -> bool {
    if let Some(status) = filter.status {
        if comic.status != status {
            return false;
        }
    }
    if let Some(query) = filter.query.as_deref() {
        let needle = query.trim().to_ascii_lowercase();
        if !needle.is_empty() {
            let title = comic.title.to_ascii_lowercase();
            let path = comic.rel_path.to_ascii_lowercase();
            let series = comic.series.as_deref().unwrap_or("").to_ascii_lowercase();
            let writer = comic.writer.as_deref().unwrap_or("").to_ascii_lowercase();
            if !title.contains(&needle)
                && !path.contains(&needle)
                && !series.contains(&needle)
                && !writer.contains(&needle)
            {
                return false;
            }
        }
    }
    true
}

fn sort_comics(comics: &mut [ComicRecord], sort: LibrarySort) {
    match sort {
        LibrarySort::Recent => comics.sort_by(|a, b| {
            b.last_read_at
                .cmp(&a.last_read_at)
                .then(b.added_at.cmp(&a.added_at))
                .then(a.title.cmp(&b.title))
        }),
        LibrarySort::TitleAsc => comics.sort_by(|a, b| a.title.cmp(&b.title)),
        LibrarySort::TitleDesc => comics.sort_by(|a, b| b.title.cmp(&a.title)),
        LibrarySort::InProgress => comics.sort_by(|a, b| {
            status_rank_in_progress(a.status)
                .cmp(&status_rank_in_progress(b.status))
                .then(a.title.cmp(&b.title))
        }),
        LibrarySort::UnreadFirst => comics.sort_by(|a, b| {
            status_rank_unread(a.status)
                .cmp(&status_rank_unread(b.status))
                .then(a.title.cmp(&b.title))
        }),
    }
}

fn status_rank_in_progress(status: ReadStatus) -> u8 {
    match status {
        ReadStatus::Reading => 0,
        ReadStatus::Unread => 1,
        ReadStatus::Finished => 2,
    }
}

fn status_rank_unread(status: ReadStatus) -> u8 {
    match status {
        ReadStatus::Unread => 0,
        ReadStatus::Reading => 1,
        ReadStatus::Finished => 2,
    }
}

fn first_cover<'a>(comics: &[&'a ComicRecord]) -> Option<&'a ComicRecord> {
    comics.iter().copied().min_by(|a, b| a.title.cmp(&b.title))
}

fn folder_prefix(folder_rel_path: &str) -> String {
    if folder_rel_path.is_empty() {
        String::new()
    } else {
        format!("{folder_rel_path}/")
    }
}

fn strip_folder_prefix<'a>(rel_path: &'a str, folder_rel_path: &str) -> Option<&'a str> {
    if folder_rel_path.is_empty() {
        Some(rel_path)
    } else {
        rel_path.strip_prefix(&format!("{folder_rel_path}/"))
    }
}

fn now_millis() -> Result<i64, LibraryError> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| LibraryError::OutOfRange)?;
    i64::try_from(duration.as_millis()).map_err(|_| LibraryError::OutOfRange)
}

fn u64_to_i64(value: u64) -> Result<i64, LibraryError> {
    i64::try_from(value).map_err(|_| LibraryError::OutOfRange)
}

fn i64_to_u64(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

fn i64_to_u32(value: i64) -> u32 {
    u32::try_from(value).unwrap_or(0)
}

fn optional_u32(value: Option<i64>) -> Option<u32> {
    value.and_then(|v| u32::try_from(v).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_db() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("pelta-libdb-{}-{nanos}.sqlite", std::process::id()))
    }

    #[test]
    fn schema_version_is_two_and_migration_is_idempotent() {
        let path = temp_db();
        let db = LibraryDb::open(&path).expect("open");
        assert_eq!(db.schema_version().expect("version"), 2);
        drop(db);
        let db = LibraryDb::open(&path).expect("reopen");
        assert_eq!(db.schema_version().expect("version again"), 2);
        let tables: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('comics', 'standalone_progress')",
                [],
                |row| row.get(0),
            )
            .expect("tables");
        assert_eq!(tables, 2, "comics and standalone_progress must exist");
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn migrates_real_v1_database_to_v2() {
        let path = temp_db();
        {
            let conn = rusqlite::Connection::open(&path).expect("create v1");
            conn.execute_batch(
                "
                CREATE TABLE comics (
                    id INTEGER PRIMARY KEY,
                    rel_path TEXT UNIQUE NOT NULL,
                    title TEXT NOT NULL,
                    format TEXT NOT NULL,
                    file_size INTEGER NOT NULL,
                    modified_at INTEGER NOT NULL,
                    fingerprint TEXT NOT NULL,
                    page_count INTEGER,
                    current_page INTEGER NOT NULL DEFAULT 0,
                    status TEXT NOT NULL DEFAULT 'unread',
                    last_read_at INTEGER,
                    added_at INTEGER NOT NULL
                );
                CREATE TABLE standalone_progress (
                    canonical_path TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    page_count INTEGER,
                    current_page INTEGER NOT NULL DEFAULT 0,
                    status TEXT NOT NULL DEFAULT 'unread',
                    last_read_at INTEGER NOT NULL
                );
                INSERT INTO comics (rel_path, title, format, file_size, modified_at, fingerprint, page_count, current_page, status, last_read_at, added_at)
                VALUES ('book.cbz', 'book', 'cbz', 10, 1, 'fp', 2, 1, 'reading', 5, 1);
                PRAGMA user_version = 1;
                ",
            )
            .expect("v1 schema");
        }

        let db = LibraryDb::open(&path).expect("migrate");
        assert_eq!(db.schema_version().expect("version"), 2);
        let comic = db.get_comic(1).expect("get").expect("row");
        assert_eq!(comic.title, "book");
        assert_eq!(comic.current_page, 1);
        assert_eq!(comic.status, ReadStatus::Reading);
        assert_eq!(comic.series, None);
        assert_eq!(comic.issue_number, None);
        assert_eq!(comic.writer, None);
        assert_eq!(comic.year, None);
        drop(db);

        let db = LibraryDb::open(&path).expect("reopen v2");
        assert_eq!(db.schema_version().expect("version again"), 2);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }
}
