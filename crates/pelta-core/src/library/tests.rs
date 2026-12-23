//! Library integration tests: scan, progress, thumbs, and file operations.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::{
    Library, LibraryConfig, LibraryError, LibraryFilter, LibraryNode, LibrarySort, ReadStatus,
};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/archive")
        .join(name)
}

fn temp_root(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "pelta-library-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("temp root");
    dir
}

fn open_library(root: &Path) -> Library {
    let config = LibraryConfig {
        root_dir: root.to_path_buf(),
        db_path: root.join(".pelta-test").join("library.db"),
        thumbs_dir: root.join(".pelta-test").join("thumbs"),
    };
    Library::open(config).expect("open library")
}

fn copy_fixture(name: &str, dest: &Path) {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).expect("parent");
    }
    fs::copy(fixture(name), dest).expect("copy fixture");
}

fn comics_in(nodes: &[LibraryNode]) -> Vec<&super::ComicRecord> {
    nodes
        .iter()
        .filter_map(|node| match node {
            LibraryNode::Comic(comic) => Some(comic),
            LibraryNode::Folder(_) => None,
        })
        .collect()
}

fn folders_in(nodes: &[LibraryNode]) -> Vec<&super::FolderSummary> {
    nodes
        .iter()
        .filter_map(|node| match node {
            LibraryNode::Folder(folder) => Some(folder),
            LibraryNode::Comic(_) => None,
        })
        .collect()
}

#[test]
fn nested_scan_builds_folder_stacks_and_loose_comics() {
    let root = temp_root("nested");
    copy_fixture("tiny.cbz", &root.join("loose.cbz"));
    copy_fixture("tiny.cbt", &root.join("series").join("issue-1.cbt"));
    copy_fixture(
        "nested.cbz",
        &root.join("series").join("nested").join("issue-2.cbz"),
    );

    let library = open_library(&root);
    let summary = library.scan().expect("scan");
    assert_eq!(summary.comics_found, 3, "{summary:?}");

    let root_nodes = library
        .list_nodes_in_folder("", &LibraryFilter::default(), LibrarySort::TitleAsc)
        .expect("list root");
    let folders = folders_in(&root_nodes);
    let comics = comics_in(&root_nodes);
    assert_eq!(folders.len(), 1, "{root_nodes:?}");
    assert_eq!(folders[0].name, "series");
    assert_eq!(folders[0].item_count, 2, "stack counts nested comics");
    assert!(
        folders[0].cover_comic_id.is_some(),
        "stack has a cover comic"
    );
    assert_eq!(comics.len(), 1);
    assert_eq!(comics[0].rel_path, "loose.cbz");

    let series = library
        .list_nodes_in_folder("series", &LibraryFilter::default(), LibrarySort::TitleAsc)
        .expect("list series");
    assert_eq!(folders_in(&series).len(), 1);
    assert_eq!(comics_in(&series).len(), 1);
    assert_eq!(comics_in(&series)[0].rel_path, "series/issue-1.cbt");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn scan_ignores_pdf_and_hidden_files() {
    let root = temp_root("ignore");
    copy_fixture("tiny.cbz", &root.join("keep.cbz"));
    copy_fixture("stub.pdf", &root.join("skip.pdf"));
    copy_fixture("tiny.cbz", &root.join(".hidden.cbz"));
    copy_fixture("tiny.cbz", &root.join(".secret").join("inside.cbz"));
    fs::write(root.join("notes.txt"), b"not a comic").expect("txt");

    let library = open_library(&root);
    let summary = library.scan().expect("scan");
    assert_eq!(summary.comics_found, 1, "{summary:?}");
    let nodes = library
        .list_nodes_in_folder("", &LibraryFilter::default(), LibrarySort::TitleAsc)
        .expect("list");
    assert_eq!(comics_in(&nodes).len(), 1);
    assert_eq!(comics_in(&nodes)[0].title, "keep");
    assert_eq!(folders_in(&nodes).len(), 0, "hidden folders are skipped");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn move_item_preserves_progress() {
    let root = temp_root("move-item");
    copy_fixture("tiny.cbz", &root.join("book.cbz"));
    let library = open_library(&root);
    library.scan().expect("scan");
    let comic = library
        .search_comics("book", LibrarySort::TitleAsc)
        .expect("search")
        .into_iter()
        .next()
        .expect("comic");
    library.update_progress(comic.id, 0, 2).expect("progress");
    library.create_folder("", "Archive").expect("folder");
    library.move_item("book.cbz", "Archive").expect("move");

    let moved = library.get_comic(comic.id).expect("get").expect("row");
    assert_eq!(moved.rel_path, "Archive/book.cbz");
    assert_eq!(moved.current_page, 0);
    assert_eq!(moved.status, ReadStatus::Reading);
    assert_eq!(moved.id, comic.id);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn external_move_and_rescan_rematches_fingerprint() {
    let root = temp_root("ext-move");
    copy_fixture("tiny.cbz", &root.join("book.cbz"));
    let library = open_library(&root);
    library.scan().expect("scan");
    let comic = library
        .search_comics("book", LibrarySort::TitleAsc)
        .expect("search")
        .into_iter()
        .next()
        .expect("comic");
    library.update_progress(comic.id, 0, 2).expect("progress");

    fs::create_dir_all(root.join("Moved")).expect("dir");
    fs::rename(
        root.join("book.cbz"),
        root.join("Moved").join("renamed.cbz"),
    )
    .expect("rename");

    let summary = library.scan().expect("rescan");
    assert_eq!(summary.rematched, 1, "{summary:?}");
    let moved = library.get_comic(comic.id).expect("get").expect("row");
    assert_eq!(moved.rel_path, "Moved/renamed.cbz");
    assert_eq!(moved.current_page, 0);
    assert_eq!(moved.status, ReadStatus::Reading);
    assert_eq!(moved.id, comic.id);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn standalone_progress_round_trip() {
    let root = temp_root("standalone");
    let file = root.join("outside.cbz");
    copy_fixture("tiny.cbz", &file);
    let library = open_library(&root);
    library
        .update_standalone_progress(&file, 0, 2)
        .expect("save");
    let loaded = library
        .get_standalone_progress(&file)
        .expect("load")
        .expect("row");
    assert_eq!(loaded.current_page, 0);
    assert_eq!(loaded.page_count, Some(2));
    assert_eq!(loaded.status, ReadStatus::Reading);
    assert_eq!(loaded.title, "outside");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn thumbnail_cache_hit_and_mtime_invalidation() {
    let root = temp_root("thumbs");
    let comic_path = root.join("cover.cbz");
    copy_fixture("tiny.cbz", &comic_path);
    let library = open_library(&root);
    library.scan().expect("scan");
    let comic = library
        .search_comics("cover", LibrarySort::TitleAsc)
        .expect("search")
        .into_iter()
        .next()
        .expect("comic");

    assert!(library.get_cached_thumb(&comic).is_none(), "cold cache");
    let first = library.ensure_thumb(&comic).expect("generate");
    assert!(first.is_file(), "{}", first.display());
    let bytes = fs::read(&first).expect("jpeg");
    assert!(bytes.starts_with(&[0xFF, 0xD8]), "JPEG SOI marker");
    let hit = library.get_cached_thumb(&comic).expect("cache hit");
    assert_eq!(hit, first);
    let second = library.ensure_thumb(&comic).expect("reuse");
    assert_eq!(second, first);

    let later = SystemTime::now()
        .checked_add(Duration::from_secs(5))
        .expect("mtime");
    File::options()
        .write(true)
        .open(&comic_path)
        .expect("open comic")
        .set_modified(later)
        .expect("set mtime");
    library.scan().expect("rescan after mtime");
    let updated = library.get_comic(comic.id).expect("get").expect("row");
    assert_ne!(updated.modified_at, comic.modified_at, "mtime stored");
    assert!(
        library.get_cached_thumb(&updated).is_none(),
        "mtime change must miss the old cache key"
    );
    let regenerated = library.ensure_thumb(&updated).expect("regen");
    assert_ne!(regenerated, first, "new key after mtime change");
    assert!(regenerated.is_file());

    library.clear_thumb_cache().expect("clear");
    assert!(library.get_cached_thumb(&updated).is_none());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn add_files_copies_without_touching_source_and_renames_collisions() {
    let root = temp_root("add");
    let source_dir = temp_root("add-src");
    let source = source_dir.join("hero.cbz");
    copy_fixture("tiny.cbz", &source);
    let before = fs::read(&source).expect("source bytes");

    let library = open_library(&root);
    let first = library
        .add_files("", std::slice::from_ref(&source))
        .expect("first copy");
    assert_eq!(first.len(), 1);
    assert!(first[0].ends_with("hero.cbz"));
    let second = library
        .add_files("", std::slice::from_ref(&source))
        .expect("collision copy");
    assert!(
        second[0]
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|name| name == "hero (2).cbz"),
        "{second:?}"
    );
    let after = fs::read(&source).expect("source still there");
    assert_eq!(before, after, "source bytes unchanged");
    assert!(source.is_file(), "source path unchanged");

    let err = library
        .add_files("../escape", std::slice::from_ref(&source))
        .unwrap_err();
    assert!(matches!(err, LibraryError::PathTraversal(_)), "{err}");

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&source_dir);
}

#[test]
fn remove_item_uses_trash_and_never_unlinks_on_failure() {
    let root = temp_root("trash");
    let comic_path = root.join("gone.cbz");
    copy_fixture("tiny.cbz", &comic_path);
    let library = open_library(&root);
    library.scan().expect("scan");

    match library.remove_item("gone.cbz") {
        Ok(()) => {
            assert!(!comic_path.exists(), "trashed file leaves the library");
            let nodes = library
                .list_nodes_in_folder("", &LibraryFilter::default(), LibrarySort::TitleAsc)
                .expect("list");
            assert_eq!(
                comics_in(&nodes).len(),
                0,
                "trashed comic leaves the listing"
            );
        }
        Err(LibraryError::TrashFailed(_)) => {
            assert!(
                comic_path.is_file(),
                "Trash failure must leave the file in place"
            );
        }
        Err(other) => panic!("unexpected remove error: {other}"),
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn continue_reading_lists_in_progress_comics() {
    let root = temp_root("continue");
    copy_fixture("tiny.cbz", &root.join("a.cbz"));
    copy_fixture("tiny.cbt", &root.join("b.cbt"));
    let library = open_library(&root);
    library.scan().expect("scan");
    let comics = library
        .search_comics("", LibrarySort::TitleAsc)
        .expect("all");
    library
        .update_progress(comics[0].id, 0, 2)
        .expect("progress");
    let reading = library.continue_reading(10).expect("continue");
    assert_eq!(reading.len(), 1);
    assert_eq!(reading[0].id, comics[0].id);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn schema_version_is_two_after_open() {
    let root = temp_root("schema");
    let library = open_library(&root);
    assert_eq!(library.schema_version().expect("version"), 2);
    drop(library);
    let library = open_library(&root);
    assert_eq!(library.schema_version().expect("reopen"), 2);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn warm_rescan_fifty_cbz_under_100ms() {
    let root = temp_root("perf");
    for i in 0..50 {
        copy_fixture("tiny.cbz", &root.join(format!("issue-{i:02}.cbz")));
    }
    let library = open_library(&root);

    let cold_start = Instant::now();
    let cold = library.scan().expect("cold scan");
    let cold_elapsed = cold_start.elapsed();
    assert_eq!(cold.comics_found, 50, "{cold:?}");

    let warm_start = Instant::now();
    let warm = library.scan().expect("warm scan");
    let warm_elapsed = warm_start.elapsed();
    assert_eq!(warm.comics_found, 50, "{warm:?}");
    assert_eq!(warm.added, 0, "{warm:?}");
    assert_eq!(warm.updated, 0, "{warm:?}");
    assert_eq!(warm.rematched, 0, "{warm:?}");

    println!(
        "50-CBZ scan timing: cold={:.3} ms warm={:.3} ms",
        cold_elapsed.as_secs_f64() * 1000.0,
        warm_elapsed.as_secs_f64() * 1000.0
    );

    if !cfg!(debug_assertions) {
        assert!(
            warm_elapsed < Duration::from_millis(100),
            "warm rescan took {warm_elapsed:?}, gate is 100 ms"
        );
    }

    let _ = fs::remove_dir_all(&root);
}

fn write_cbz_with_comic_info(dest: &Path, series: &str, writer: &str) {
    let comic = crate::ComicArchive::open(fixture("tiny.cbz")).expect("open tiny");
    let page0 = comic.read_page(0).expect("page 0");
    let file = File::create(dest).expect("create cbz");
    let mut zip = zip::ZipWriter::new(file);
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("page_1.png", opts).expect("page");
    zip.write_all(&page0).expect("write page");
    zip.start_file("ComicInfo.xml", opts).expect("xml");
    let xml = format!(
        "<ComicInfo><Series>{series}</Series><Writer>{writer}</Writer><Number>3</Number><Year>2020</Year></ComicInfo>"
    );
    zip.write_all(xml.as_bytes()).expect("write xml");
    zip.finish().expect("finish");
}

#[test]
fn scan_indexes_comic_info_and_search_matches_series_or_writer() {
    let root = temp_root("comicinfo");
    write_cbz_with_comic_info(&root.join("issue.cbz"), "Saga", "Vaughan");
    copy_fixture("tiny.cbz", &root.join("plain.cbz"));

    let library = open_library(&root);
    library.scan().expect("scan");
    let issue = library
        .search_comics("issue", LibrarySort::TitleAsc)
        .expect("search title")
        .into_iter()
        .next()
        .expect("issue");
    assert_eq!(issue.series.as_deref(), Some("Saga"));
    assert_eq!(issue.writer.as_deref(), Some("Vaughan"));
    assert_eq!(issue.issue_number.as_deref(), Some("3"));
    assert_eq!(issue.year, Some(2020));

    let by_series = library
        .search_comics("saga", LibrarySort::TitleAsc)
        .expect("search series");
    assert_eq!(by_series.len(), 1, "{by_series:?}");
    assert_eq!(by_series[0].id, issue.id);

    let by_writer = library
        .search_comics("vaughan", LibrarySort::TitleAsc)
        .expect("search writer");
    assert_eq!(by_writer.len(), 1, "{by_writer:?}");
    assert_eq!(by_writer[0].id, issue.id);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mark_read_and_mark_unread_update_status_and_page() {
    let root = temp_root("marks");
    copy_fixture("tiny.cbz", &root.join("book.cbz"));
    let library = open_library(&root);
    library.scan().expect("scan");
    let comic = library
        .search_comics("book", LibrarySort::TitleAsc)
        .expect("search")
        .into_iter()
        .next()
        .expect("comic");
    library.update_progress(comic.id, 0, 2).expect("progress");

    library.mark_read(comic.id).expect("mark read");
    let read = library.get_comic(comic.id).expect("get").expect("row");
    assert_eq!(read.status, ReadStatus::Finished);
    assert_eq!(read.current_page, 1);

    library.mark_unread(comic.id).expect("mark unread");
    let unread = library.get_comic(comic.id).expect("get").expect("row");
    assert_eq!(unread.status, ReadStatus::Unread);
    assert_eq!(unread.current_page, 0);
    assert_eq!(unread.last_read_at, None);

    let missing = library.mark_read(9_999).unwrap_err();
    assert!(matches!(missing, LibraryError::NotFound(_)), "{missing}");

    let _ = fs::remove_dir_all(&root);
}
