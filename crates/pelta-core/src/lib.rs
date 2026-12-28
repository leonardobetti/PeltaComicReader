//! Shared comic-archive, library, reading, settings, and image-processing core for Pelta.
//!
//! This crate has no UI toolkit dependency. Desktop, mobile, and other shells
//! consume the archive, library, reading-order, settings, and image pipeline APIs.

#![doc(html_no_source)]

pub mod archive;
pub mod auto_levels;
pub mod image_proc;
pub mod library;
pub mod matte;
pub mod metadata;
pub mod reading;
pub mod settings;

pub use archive::{ArchiveError, ComicArchive};
pub use image_proc::{
    decode_rgba, process_decoded_rgba, process_page, CacheKey, ProcessCache, ProcessError,
    ProcessedPage,
};
pub use library::{
    ComicRecord, FolderSummary, Library, LibraryConfig, LibraryError, LibraryFilter, LibraryNode,
    LibrarySort, ReadStatus, ScanSummary, StandaloneProgress,
};
pub use matte::{detect_page, detect_spread, Detection, Rgb};
pub use metadata::{parse_comic_info_xml, ComicMetadata};
pub use reading::{
    can_go_next, can_go_prev, display_pages, is_wide_page, next_anchor, prev_anchor,
    step_visual_left, step_visual_right, view_for_page, view_for_page_with_wide, PageView,
    ReadingDirection,
};
pub use settings::{
    AppSettings, FitMode, ImageProcessingSettings, ReadingMode, ReadingSettings, ScalingMode,
    SettingsError,
};
