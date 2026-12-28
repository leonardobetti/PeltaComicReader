//! Comic Library view-model, filtering helpers, and main view orchestration.

mod dialogs;
mod grid;
mod list;
mod toolbar;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    deferred, div, prelude::*, px, rgb, rgba, Context, ExternalPaths, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, SharedString, StatefulInteractiveElement,
    Styled, UniformListScrollHandle, Window,
};
use gpui_kit::assets::IconName;
use pelta_core::{
    library::is_supported_comic, ComicRecord, FolderSummary, LibraryNode, LibrarySort, ReadStatus,
};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::prefs::LibraryLayout;
use crate::theme::ThemePalette;

/// Payload carried while dragging a comic onto a sidebar folder.
#[derive(Debug, Clone)]
pub(crate) struct DraggedComic {
    /// Relative path of the comic inside the library root.
    pub(crate) rel_path: String,
    /// Display title shown in the drag ghost.
    pub(crate) title: String,
}

/// Compact pill painted under the cursor while dragging a comic.
pub(crate) struct DragGhost {
    /// Comic title.
    pub(crate) title: String,
    /// Active palette.
    pub(crate) palette: ThemePalette,
}

impl Render for DragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        div()
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(6.0))
            .bg(rgb(self.palette.surface_elevated))
            .border_1()
            .border_color(rgb(self.palette.accent))
            .text_size(px(12.5))
            .text_color(rgb(self.palette.text))
            .shadow_lg()
            .child(self.title.clone())
    }
}

/// Which text field currently owns keyboard / IME input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum InputTarget {
    /// No library text field is focused.
    #[default]
    None,
    /// Toolbar search box.
    Search,
    /// New-folder dialog name.
    NewFolder,
    /// Rename-folder dialog name.
    RenameFolder,
    /// Move dialog custom folder name.
    MoveFolder,
}

/// Modal overlay currently shown over the library.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum LibraryDialog {
    /// No dialog.
    #[default]
    None,
    /// Create a folder in the current stack.
    NewFolder,
    /// Rename an existing folder.
    RenameFolder(RenameFolderDialog),
    /// Move one comic into another folder.
    Move(MoveDialog),
    /// Confirm sending a comic or folder to the system Trash.
    ConfirmTrash(ConfirmTrashDialog),
}

/// Whether a rename dialog targets a folder or a comic file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenameTarget {
    /// Folder directory.
    Folder,
    /// Comic archive or PDF file (extension preserved).
    Comic,
}

/// State for the Rename Folder / Comic overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RenameFolderDialog {
    /// Current relative path of the folder or comic.
    pub(crate) rel_path: String,
    /// Draft new name (stem only for comics).
    pub(crate) new_name: String,
    /// Whether this targets a folder or a comic.
    pub(crate) target: RenameTarget,
}

/// State for the Move Comic overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MoveDialog {
    /// Comic SQLite id.
    pub(crate) comic_id: i64,
    /// Current relative path of the comic file.
    pub(crate) rel_path: String,
    /// Display title.
    pub(crate) title: String,
    /// Destination folder relative path (`""` is the library root).
    pub(crate) dest_rel: String,
    /// Optional new folder name typed by the user.
    pub(crate) new_folder: String,
}

/// State for the Remove to Trash overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfirmTrashDialog {
    /// Relative path of the file or folder to trash.
    pub(crate) rel_path: String,
    /// Display title shown in the confirmation copy.
    pub(crate) title: String,
}

/// Reactive in-memory library browser state.
#[derive(Debug, Clone)]
pub(crate) struct LibraryViewState {
    /// Current folder relative path (`""` is the library root).
    pub(crate) folder_rel_path: String,
    /// Direct children of [`Self::folder_rel_path`].
    pub(crate) nodes: Vec<LibraryNode>,
    /// Comics currently in progress.
    pub(crate) continue_reading: Vec<ComicRecord>,
    /// Live title search.
    pub(crate) search_query: String,
    /// Active sort order.
    pub(crate) sort: LibrarySort,
    /// Active status / query filter.
    pub(crate) filter: pelta_core::LibraryFilter,
    /// Cached JPEG cover paths keyed by comic id.
    pub(crate) thumb_paths: HashMap<i64, PathBuf>,
    /// True while a background scan is running.
    pub(crate) is_scanning: bool,
    /// Recoverable error or status shown above the grid.
    pub(crate) status_banner: Option<String>,
    /// Open modal, if any.
    pub(crate) dialog: LibraryDialog,
    /// Draft name for [`LibraryDialog::NewFolder`].
    pub(crate) new_folder_name: String,
    /// Folders offered by the Move dialog, including root.
    pub(crate) move_folders: Vec<(String, String)>,
    /// All folder stacks for the sidebar.
    pub(crate) sidebar_folders: Vec<FolderSummary>,
    /// Which text field is active.
    pub(crate) input_target: InputTarget,
    /// True after the first listing for the current library handle.
    pub(crate) listed: bool,
    /// Comic id whose overflow menu is open, if any.
    pub(crate) open_card_menu: Option<i64>,
    /// Folder relative path whose overflow menu is open, if any.
    pub(crate) open_folder_menu: Option<String>,
    /// Persistent scroll handle for the virtualized grid view.
    pub(crate) grid_scroll: UniformListScrollHandle,
    /// Persistent scroll handle for the virtualized list view.
    pub(crate) list_scroll: UniformListScrollHandle,
}

impl Default for LibraryViewState {
    fn default() -> Self {
        Self {
            folder_rel_path: String::new(),
            nodes: Vec::new(),
            continue_reading: Vec::new(),
            search_query: String::new(),
            sort: LibrarySort::Recent,
            filter: pelta_core::LibraryFilter::default(),
            thumb_paths: HashMap::new(),
            is_scanning: false,
            status_banner: None,
            dialog: LibraryDialog::None,
            new_folder_name: String::new(),
            move_folders: Vec::new(),
            sidebar_folders: Vec::new(),
            input_target: InputTarget::None,
            listed: false,
            open_card_menu: None,
            open_folder_menu: None,
            grid_scroll: UniformListScrollHandle::new(),
            list_scroll: UniformListScrollHandle::new(),
        }
    }
}

impl LibraryViewState {
    /// Open the New Folder dialog and focus its name field.
    pub(crate) fn open_new_folder(&mut self) {
        self.dialog = LibraryDialog::NewFolder;
        self.new_folder_name.clear();
        self.input_target = InputTarget::NewFolder;
        self.open_card_menu = None;
        self.open_folder_menu = None;
    }

    /// Open the Rename Folder dialog prefilled with `current_name`.
    pub(crate) fn open_rename_folder(&mut self, rel_path: String, current_name: String) {
        self.dialog = LibraryDialog::RenameFolder(RenameFolderDialog {
            rel_path,
            new_name: current_name,
            target: RenameTarget::Folder,
        });
        self.input_target = InputTarget::RenameFolder;
        self.open_card_menu = None;
        self.open_folder_menu = None;
    }

    /// Open the Rename Comic dialog prefilled with `current_title`.
    pub(crate) fn open_rename_comic(&mut self, rel_path: String, current_title: String) {
        self.dialog = LibraryDialog::RenameFolder(RenameFolderDialog {
            rel_path,
            new_name: current_title,
            target: RenameTarget::Comic,
        });
        self.input_target = InputTarget::RenameFolder;
        self.open_card_menu = None;
        self.open_folder_menu = None;
    }

    /// Open the Move dialog for `comic`.
    pub(crate) fn open_move(&mut self, comic: &ComicRecord, folders: Vec<(String, String)>) {
        self.dialog = LibraryDialog::Move(MoveDialog {
            comic_id: comic.id,
            rel_path: comic.rel_path.clone(),
            title: comic.title.clone(),
            dest_rel: String::new(),
            new_folder: String::new(),
        });
        self.move_folders = folders;
        self.input_target = InputTarget::None;
        self.open_card_menu = None;
    }

    /// Open the Trash confirmation for `rel_path`.
    pub(crate) fn open_trash(&mut self, rel_path: String, title: String) {
        self.dialog = LibraryDialog::ConfirmTrash(ConfirmTrashDialog { rel_path, title });
        self.input_target = InputTarget::None;
        self.open_card_menu = None;
    }

    /// Toggle the overflow menu for `comic_id`.
    pub(crate) fn toggle_card_menu(&mut self, comic_id: i64) {
        self.open_folder_menu = None;
        self.open_card_menu = if self.open_card_menu == Some(comic_id) {
            None
        } else {
            Some(comic_id)
        };
    }

    /// Toggle the overflow menu for folder `rel_path`.
    pub(crate) fn toggle_folder_menu(&mut self, rel_path: String) {
        self.open_card_menu = None;
        self.open_folder_menu = if self.open_folder_menu.as_deref() == Some(rel_path.as_str()) {
            None
        } else {
            Some(rel_path)
        };
    }

    /// Close any open comic or folder overflow menu.
    pub(crate) fn close_card_menu(&mut self) {
        self.open_card_menu = None;
        self.open_folder_menu = None;
    }

    /// Close any open dialog and return typing to the search box.
    pub(crate) fn cancel_dialog(&mut self) {
        self.dialog = LibraryDialog::None;
        self.new_folder_name.clear();
        self.input_target = InputTarget::Search;
        self.open_card_menu = None;
        self.open_folder_menu = None;
    }

    /// Mutable access to the text buffer for the active input.
    pub(crate) fn active_text_mut(&mut self) -> Option<&mut String> {
        match self.input_target {
            InputTarget::None => None,
            InputTarget::Search => Some(&mut self.search_query),
            InputTarget::NewFolder => Some(&mut self.new_folder_name),
            InputTarget::RenameFolder => match &mut self.dialog {
                LibraryDialog::RenameFolder(dialog) => Some(&mut dialog.new_name),
                _ => None,
            },
            InputTarget::MoveFolder => match &mut self.dialog {
                LibraryDialog::Move(dialog) => Some(&mut dialog.new_folder),
                _ => None,
            },
        }
    }

    /// Shared access to the text buffer for the active input.
    pub(crate) fn active_text(&self) -> Option<&str> {
        match self.input_target {
            InputTarget::None => None,
            InputTarget::Search => Some(self.search_query.as_str()),
            InputTarget::NewFolder => Some(self.new_folder_name.as_str()),
            InputTarget::RenameFolder => match &self.dialog {
                LibraryDialog::RenameFolder(dialog) => Some(dialog.new_name.as_str()),
                _ => None,
            },
            InputTarget::MoveFolder => match &self.dialog {
                LibraryDialog::Move(dialog) => Some(dialog.new_folder.as_str()),
                _ => None,
            },
        }
    }
}

/// Visibility of the Mark as Read / Unread actions in a comic's overflow menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReadMenuActions {
    /// Show "Mark as Read" when status != `Finished`.
    pub(crate) show_mark_read: bool,
    /// Show "Mark as Unread" when status != `Unread`.
    pub(crate) show_mark_unread: bool,
}

/// Decide which Mark Read / Unread menu items should appear for `status`.
#[must_use]
pub(crate) fn comic_read_actions(status: ReadStatus) -> ReadMenuActions {
    ReadMenuActions {
        show_mark_read: status != ReadStatus::Finished,
        show_mark_unread: status != ReadStatus::Unread,
    }
}

/// Concise `ComicInfo.xml` subtitle for grid cards (`Series #Issue` or `Writer`).
#[must_use]
pub(crate) fn comic_card_subtitle(comic: &ComicRecord) -> Option<String> {
    if let Some(series_issue) = format_series_issue(comic) {
        return Some(series_issue);
    }
    if let Some(writer) = trimmed_non_empty(comic.writer.as_deref()) {
        return Some(writer.to_owned());
    }
    comic.year.filter(|&y| y > 0).map(|y| y.to_string())
}

/// Metadata summary for compact list rows (`Series #Issue · Writer · Year`).
#[must_use]
pub(crate) fn comic_list_metadata(comic: &ComicRecord) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(series_issue) = format_series_issue(comic) {
        parts.push(series_issue);
    }
    if let Some(writer) = trimmed_non_empty(comic.writer.as_deref()) {
        parts.push(writer.to_owned());
    }
    if let Some(year) = comic.year.filter(|&y| y > 0) {
        parts.push(year.to_string());
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

fn format_series_issue(comic: &ComicRecord) -> Option<String> {
    let series = trimmed_non_empty(comic.series.as_deref());
    let issue = trimmed_non_empty(comic.issue_number.as_deref());
    match (series, issue) {
        (Some(s), Some(n)) => Some(format!("{s} #{n}")),
        (Some(s), None) => Some(s.to_owned()),
        (None, Some(n)) => Some(format!("#{n}")),
        (None, None) => None,
    }
}

fn trimmed_non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

/// Whether a comic overflow menu is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OverflowMenu {
    /// Menu is open for this comic.
    Open,
    /// Menu is closed.
    Closed,
}

/// One breadcrumb segment: display label and folder relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Breadcrumb {
    /// Segment label.
    pub(crate) label: String,
    /// Folder relative path this segment opens (`""` is the root).
    pub(crate) rel_path: String,
}

/// Build clickable breadcrumb segments for `folder_rel_path`.
pub(crate) fn breadcrumbs(root_label: &str, folder_rel_path: &str) -> Vec<Breadcrumb> {
    let mut crumbs = vec![Breadcrumb {
        label: root_label.to_owned(),
        rel_path: String::new(),
    }];
    if folder_rel_path.is_empty() {
        return crumbs;
    }
    let mut acc = String::new();
    for segment in folder_rel_path.split('/') {
        if segment.is_empty() {
            continue;
        }
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(segment);
        crumbs.push(Breadcrumb {
            label: segment.to_owned(),
            rel_path: acc.clone(),
        });
    }
    crumbs
}

/// Filter and sort folder nodes for the current view-model.
pub(crate) fn visible_nodes(
    nodes: &[LibraryNode],
    query: &str,
    sort: LibrarySort,
    status: Option<ReadStatus>,
) -> Vec<LibraryNode> {
    let needle = query.trim().to_lowercase();
    let mut folders = Vec::new();
    let mut comics = Vec::new();
    for node in nodes {
        match node {
            LibraryNode::Folder(folder) => {
                if needle.is_empty() || folder.name.to_lowercase().contains(&needle) {
                    folders.push(LibraryNode::Folder(folder.clone()));
                }
            }
            LibraryNode::Comic(comic) => {
                if comic_visible(comic, &needle, status) {
                    comics.push(comic.clone());
                }
            }
        }
    }
    folders.sort_by(|a, b| folder_name(a).cmp(folder_name(b)));
    sort_comics(&mut comics, sort);
    folders
        .into_iter()
        .chain(comics.into_iter().map(LibraryNode::Comic))
        .collect()
}

fn comic_visible(comic: &ComicRecord, needle: &str, status: Option<ReadStatus>) -> bool {
    if let Some(wanted) = status {
        if comic.status != wanted {
            return false;
        }
    }
    needle.is_empty()
        || comic.title.to_lowercase().contains(needle)
        || comic.rel_path.to_lowercase().contains(needle)
        || comic
            .series
            .as_deref()
            .is_some_and(|s| s.to_lowercase().contains(needle))
        || comic
            .writer
            .as_deref()
            .is_some_and(|w| w.to_lowercase().contains(needle))
}

fn folder_name(node: &LibraryNode) -> &str {
    match node {
        LibraryNode::Folder(folder) => folder.name.as_str(),
        LibraryNode::Comic(comic) => comic.title.as_str(),
    }
}

fn sort_comics(comics: &mut [ComicRecord], sort: LibrarySort) {
    comics.sort_by(|a, b| match sort {
        LibrarySort::Recent => b
            .last_read_at
            .unwrap_or(0)
            .cmp(&a.last_read_at.unwrap_or(0))
            .then(b.added_at.cmp(&a.added_at))
            .then(a.title.to_lowercase().cmp(&b.title.to_lowercase())),
        LibrarySort::TitleAsc => a
            .title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then(a.rel_path.cmp(&b.rel_path)),
        LibrarySort::TitleDesc => b
            .title
            .to_lowercase()
            .cmp(&a.title.to_lowercase())
            .then(a.rel_path.cmp(&b.rel_path)),
        LibrarySort::InProgress => status_rank(a.status, ReadStatus::Reading)
            .cmp(&status_rank(b.status, ReadStatus::Reading))
            .then(a.title.to_lowercase().cmp(&b.title.to_lowercase())),
        LibrarySort::UnreadFirst => status_rank(a.status, ReadStatus::Unread)
            .cmp(&status_rank(b.status, ReadStatus::Unread))
            .then(a.title.to_lowercase().cmp(&b.title.to_lowercase())),
    });
}

fn status_rank(status: ReadStatus, preferred: ReadStatus) -> u8 {
    u8::from(status != preferred)
}

/// Direct child folders of `folder_rel_path` on disk, including empty stacks.
pub(crate) fn disk_child_folders(root: &Path, folder_rel_path: &str) -> Vec<FolderSummary> {
    let dir = if folder_rel_path.is_empty() {
        root.to_path_buf()
    } else {
        root.join(folder_rel_path)
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut folders = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let rel_path = if folder_rel_path.is_empty() {
            name.to_owned()
        } else {
            format!("{folder_rel_path}/{name}")
        };
        folders.push(FolderSummary {
            rel_path,
            name: name.to_owned(),
            item_count: 0,
            cover_comic_id: None,
            cover_rel_path: None,
            cover_fingerprint: None,
            cover_modified_at: None,
        });
    }
    folders.sort_by_key(|a| a.name.to_lowercase());
    folders
}

/// Merge SQLite folder nodes with empty directories found on disk.
pub(crate) fn merge_folder_nodes(
    nodes: Vec<LibraryNode>,
    disk_folders: Vec<FolderSummary>,
) -> Vec<LibraryNode> {
    let mut seen = std::collections::HashSet::new();
    let mut merged = Vec::new();
    for node in nodes {
        if let LibraryNode::Folder(folder) = &node {
            seen.insert(folder.rel_path.clone());
        }
        merged.push(node);
    }
    for folder in disk_folders {
        if seen.contains(&folder.rel_path) {
            continue;
        }
        merged.push(LibraryNode::Folder(folder));
    }
    merged
}

/// Recursively collect every non-hidden folder under `root` for the sidebar.
pub(crate) fn collect_sidebar_folders(root: &Path) -> Vec<FolderSummary> {
    let mut out = Vec::new();
    collect_sidebar_folders_into(root, "", &mut out);
    out.sort_by_key(|a| a.rel_path.to_lowercase());
    out
}

fn collect_sidebar_folders_into(root: &Path, rel: &str, out: &mut Vec<FolderSummary>) {
    for folder in disk_child_folders(root, rel) {
        let child_rel = folder.rel_path.clone();
        out.push(folder);
        collect_sidebar_folders_into(root, &child_rel, out);
    }
}

/// Folder choices for the Move dialog: root plus every stack.
pub(crate) fn move_folder_choices(
    root_label: &str,
    folders: &[FolderSummary],
) -> Vec<(String, String)> {
    let mut choices = vec![(String::new(), root_label.to_owned())];
    for folder in folders {
        choices.push((folder.rel_path.clone(), folder.rel_path.clone()));
    }
    choices
}

/// Keep dropped paths that look like supported comic archives.
pub(crate) fn supported_comic_paths(paths: &[PathBuf]) -> Vec<PathBuf> {
    paths
        .iter()
        .filter(|path| path.is_file() && is_supported_comic(path))
        .cloned()
        .collect()
}

/// Progress fill in `0.0..=1.0` for a comic.
pub(crate) fn progress_ratio(current_page: u32, page_count: Option<u32>) -> f32 {
    let Some(count) = page_count else {
        return 0.0;
    };
    if count == 0 {
        return 0.0;
    }
    let current = current_page.saturating_add(1).min(count);
    let current_f = f32::from(u16::try_from(current).unwrap_or(u16::MAX));
    let count_f = f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    (current_f / count_f).clamp(0.0, 1.0)
}

/// Render the full library workspace.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    window: &Window,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let layout = app.prefs.library_layout;
    let has_root = app.library.is_some();
    let visible: Arc<[LibraryNode]> = visible_nodes(
        &app.library_view.nodes,
        &app.library_view.search_query,
        app.library_view.sort,
        app.library_view.filter.status,
    )
    .into();
    let empty = visible.is_empty();
    let scanning = app.library_view.is_scanning;
    let banner = app
        .library_view
        .status_banner
        .clone()
        .or_else(|| app.status.clone());

    let showing_empty = !has_root || (empty && !scanning);
    let mut body = div().id("library-body").flex_1().min_h_0().px(px(38.0));
    if showing_empty {
        body = body.overflow_y_scroll().pb(px(24.0));
    } else {
        body = body.overflow_hidden();
    }

    if !has_root {
        body = body.child(empty_state(
            palette,
            lang,
            t(lang, Key::LibraryNoRootTitle),
            t(lang, Key::LibraryNoRootBody),
            EmptyActions::Show,
            cx,
        ));
    } else if empty && !scanning {
        let title = if !app.library_view.search_query.trim().is_empty() {
            t(lang, Key::LibraryNoMatches)
        } else {
            t(lang, Key::LibraryEmptyTitle)
        };
        let detail = t(lang, Key::LibraryEmptyBody);
        let actions = if !app.library_view.search_query.trim().is_empty() {
            EmptyActions::ClearSearch
        } else {
            EmptyActions::Show
        };
        body = body.child(empty_state(palette, lang, title, detail, actions, cx));
    } else if layout == LibraryLayout::Grid {
        body = body.child(grid::render(app, palette, window, visible, cx));
    } else {
        body = body.child(list::render(app, palette, visible, cx));
    }

    div()
        .id("library-root")
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .bg(rgb(palette.bg))
        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            this.add_dropped_comics(paths.paths(), cx);
        }))
        .track_focus(&app.library_focus_handle(cx))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
            this.on_library_root_key(event, window, cx);
        }))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.library_view.open_card_menu.is_some()
                || this.library_view.open_folder_menu.is_some()
            {
                this.close_card_menu(cx);
            }
        }))
        .child(toolbar::render(app, palette, cx))
        .when_some(banner, |el, status| {
            el.child(
                div()
                    .px(px(38.0))
                    .pb(px(8.0))
                    .text_sm()
                    .text_color(rgb(palette.danger))
                    .child(status),
            )
        })
        .child(body)
        .when(app.library_view.dialog != LibraryDialog::None, |el| {
            el.child(dialogs::render(app, palette, cx))
        })
}

/// Whether the empty library state shows Add / Choose Folder actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmptyActions {
    /// Show the call-to-action buttons.
    Show,
    /// Search yielded no matches.
    ClearSearch,
}

fn empty_state(
    palette: ThemePalette,
    lang: crate::prefs::Language,
    title: &'static str,
    body: &'static str,
    actions: EmptyActions,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .mt(px(48.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .w(px(52.0))
                .h(px(52.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .bg(rgb(palette.surface))
                .border_1()
                .border_color(rgb(palette.border))
                .child(icon(IconName::BookOpen, 24.0, palette.text_muted)),
        )
        .child(
            div()
                .text_xl()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(div().text_color(rgb(palette.text_muted)).child(body))
        .when(actions == EmptyActions::Show, |el| {
            el.child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_muted))
                    .child(t(lang, Key::LibraryPlaceholder)),
            )
        })
        .when(actions == EmptyActions::Show, |el| {
            el.child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .mt(px(8.0))
                    .child(toolbar::action_button(
                        "empty-add",
                        t(lang, Key::LibraryAddComics),
                        palette,
                        toolbar::ButtonKind::Primary,
                        cx.listener(|this, _, _, cx| this.add_comics(cx)),
                    ))
                    .child(toolbar::action_button(
                        "empty-folder",
                        t(lang, Key::LibraryChooseFolder),
                        palette,
                        toolbar::ButtonKind::Secondary,
                        cx.listener(|this, _, _, cx| this.choose_library_folder_now(cx)),
                    )),
            )
        })
        .when(actions == EmptyActions::ClearSearch, |el| {
            el.child(div().mt(px(8.0)).child(toolbar::action_button(
                "empty-clear-search",
                t(lang, Key::LibraryClearSearch),
                palette,
                toolbar::ButtonKind::Primary,
                cx.listener(|this, _, _, cx| this.clear_library_search(cx)),
            )))
        })
}

/// Always-visible overflow button over a comic cover or list row.
pub(super) fn ellipsis_button(
    id: SharedString,
    comic_id: i64,
    menu: OverflowMenu,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let scrim = if menu == OverflowMenu::Open {
        rgba(0x0000_00cc)
    } else {
        rgba(0x0000_0088)
    };
    div()
        .id(id)
        .absolute()
        .top(px(6.0))
        .right(px(6.0))
        .w(px(32.0))
        .h(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(scrim)
        .border_1()
        .border_color(rgba(0xffff_ff28))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0x0000_00cc)))
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.toggle_card_menu(comic_id, window, cx);
        }))
        .child(icon(IconName::Ellipsis, 16.0, 0x00ff_ffff))
}

/// Compact overflow button for list rows (not absolutely positioned).
pub(super) fn list_ellipsis_button(
    id: SharedString,
    comic_id: i64,
    menu: OverflowMenu,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let scrim = if menu == OverflowMenu::Open {
        rgba(0x0000_00cc)
    } else {
        rgba(0x0000_0088)
    };
    div()
        .id(id)
        .w(px(32.0))
        .h(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(scrim)
        .border_1()
        .border_color(rgba(0xffff_ff28))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0x0000_00cc)))
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.toggle_card_menu(comic_id, window, cx);
        }))
        .child(icon(IconName::Ellipsis, 16.0, 0x00ff_ffff))
}

/// Floating Mark Read/Unread, Move, and Remove to Trash menu anchored under
/// the overflow button. Wrapped in [`deferred`] so it paints above sibling
/// rows inside virtualized `uniform_list` containers.
pub(super) fn card_overflow_menu(
    comic_id: i64,
    rel_path: String,
    title: String,
    status: ReadStatus,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let move_rel = rel_path.clone();
    let rename_rel = rel_path.clone();
    let trash_rel = rel_path;
    let move_title = title.clone();
    let rename_title = title.clone();
    let trash_title = title;
    let actions = comic_read_actions(status);
    let mut menu = div()
        .id(SharedString::from(format!("comic-menu-pop-{comic_id}")))
        .occlude()
        .absolute()
        .top(px(42.0))
        .right(px(6.0))
        .w(px(212.0))
        .flex()
        .flex_col()
        .p(px(4.0))
        .rounded(px(10.0))
        .bg(rgb(palette.surface_elevated))
        .border_1()
        .border_color(rgb(palette.border))
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        );
    if actions.show_mark_read {
        menu = menu.child(menu_row(
            SharedString::from(format!("menu-mark-read-{comic_id}")),
            IconName::CircleCheck,
            t(lang, Key::LibraryMarkRead),
            palette.text,
            palette,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.mark_comic_read(comic_id, cx);
            }),
        ));
    }
    if actions.show_mark_unread {
        menu = menu.child(menu_row(
            SharedString::from(format!("menu-mark-unread-{comic_id}")),
            IconName::RotateCcw,
            t(lang, Key::LibraryMarkUnread),
            palette.text,
            palette,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.mark_comic_unread(comic_id, cx);
            }),
        ));
    }
    menu = menu
        .child(menu_row(
            SharedString::from(format!("menu-move-{comic_id}")),
            IconName::Folder,
            t(lang, Key::LibraryMove),
            palette.text,
            palette,
            cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_move_dialog(comic_id, move_rel.clone(), move_title.clone(), window, cx);
            }),
        ))
        .child(menu_row(
            SharedString::from(format!("menu-rename-{comic_id}")),
            IconName::Pencil,
            t(lang, Key::LibraryRename),
            palette.text,
            palette,
            cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_rename_comic_dialog(
                    rename_rel.clone(),
                    rename_title.clone(),
                    window,
                    cx,
                );
            }),
        ))
        .child(
            div()
                .h(px(1.0))
                .w_full()
                .my(px(4.0))
                .bg(rgb(palette.border_subtle)),
        )
        .child(menu_row(
            SharedString::from(format!("menu-trash-{comic_id}")),
            IconName::Trash,
            t(lang, Key::LibraryTrash),
            palette.danger,
            palette,
            cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_trash_dialog(trash_rel.clone(), trash_title.clone(), window, cx);
            }),
        ));
    deferred(menu).with_priority(1)
}

/// Floating Rename and Remove menu for a folder card, list row, or sidebar item.
pub(crate) fn folder_overflow_menu(
    rel_path: String,
    name: String,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let pop_id = SharedString::from(format!("folder-menu-pop-{rel_path}"));
    let rename_id = SharedString::from(format!("folder-rename-{rel_path}"));
    let trash_id = SharedString::from(format!("folder-trash-{rel_path}"));
    let rename_rel = rel_path.clone();
    let rename_name = name.clone();
    let trash_rel = rel_path;
    let trash_name = name;
    let menu = div()
        .id(pop_id)
        .occlude()
        .absolute()
        .top(px(38.0))
        .right(px(6.0))
        .w(px(176.0))
        .flex()
        .flex_col()
        .p(px(4.0))
        .rounded(px(8.0))
        .bg(rgb(palette.surface_elevated))
        .border_1()
        .border_color(rgb(palette.border))
        .shadow_lg()
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .child(menu_row(
            rename_id,
            IconName::Folder,
            t(lang, Key::LibraryRename),
            palette.text,
            palette,
            cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_rename_folder_dialog(rename_rel.clone(), rename_name.clone(), window, cx);
            }),
        ))
        .child(
            div()
                .h(px(1.0))
                .w_full()
                .my(px(4.0))
                .bg(rgb(palette.border_subtle)),
        )
        .child(menu_row(
            trash_id,
            IconName::Trash,
            t(lang, Key::LibraryTrash),
            palette.danger,
            palette,
            cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_trash_dialog(trash_rel.clone(), trash_name.clone(), window, cx);
            }),
        ));
    deferred(menu).with_priority(1)
}

/// Overflow button positioned over a folder card cover.
pub(super) fn folder_ellipsis_button(
    id: SharedString,
    rel_path: String,
    menu: OverflowMenu,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let scrim = if menu == OverflowMenu::Open {
        rgba(0x0000_00cc)
    } else {
        rgba(0x0000_0088)
    };
    div()
        .id(id)
        .absolute()
        .top(px(6.0))
        .right(px(12.0))
        .w(px(30.0))
        .h(px(30.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .bg(scrim)
        .border_1()
        .border_color(rgba(0xffff_ff28))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0x0000_00cc)))
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.toggle_folder_menu(rel_path.clone(), window, cx);
        }))
        .child(icon(IconName::Ellipsis, 15.0, 0x00ff_ffff))
}

fn menu_row(
    id: SharedString,
    glyph: IconName,
    label: &'static str,
    color: u32,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .min_h(px(36.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(6.0))
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(glyph, 16.0, color))
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pelta_core::ReadStatus;

    fn comic(id: i64, title: &str, status: ReadStatus, last_read: Option<i64>) -> ComicRecord {
        ComicRecord {
            id,
            rel_path: format!("{title}.cbz"),
            title: title.to_owned(),
            format: "cbz".into(),
            file_size: 10,
            modified_at: 1,
            fingerprint: "fp".into(),
            page_count: Some(10),
            current_page: 2,
            status,
            last_read_at: last_read,
            added_at: id,
            series: None,
            issue_number: None,
            writer: None,
            year: None,
        }
    }

    fn folder(name: &str) -> LibraryNode {
        LibraryNode::Folder(FolderSummary {
            rel_path: name.to_owned(),
            name: name.to_owned(),
            item_count: 1,
            cover_comic_id: None,
            cover_rel_path: None,
            cover_fingerprint: None,
            cover_modified_at: None,
        })
    }

    #[test]
    fn breadcrumbs_split_nested_folders() {
        let crumbs = breadcrumbs("Library", "Series A/Vol 1");
        assert_eq!(crumbs.len(), 3);
        assert_eq!(crumbs[0].rel_path, "");
        assert_eq!(crumbs[1].label, "Series A");
        assert_eq!(crumbs[1].rel_path, "Series A");
        assert_eq!(crumbs[2].rel_path, "Series A/Vol 1");
        assert_eq!(breadcrumbs("Library", "").len(), 1);
    }

    #[test]
    fn search_filter_and_sort_comics() {
        let nodes = vec![
            folder("Alpha"),
            LibraryNode::Comic(comic(1, "Zed", ReadStatus::Unread, None)),
            LibraryNode::Comic(comic(2, "Beta", ReadStatus::Reading, Some(20))),
            LibraryNode::Comic(comic(3, "Alpine", ReadStatus::Finished, Some(5))),
        ];
        let searched = visible_nodes(&nodes, "alp", LibrarySort::TitleAsc, None);
        assert_eq!(searched.len(), 2);
        match &searched[0] {
            LibraryNode::Folder(folder) => assert_eq!(folder.name, "Alpha"),
            LibraryNode::Comic(_) => panic!("folder should stay first"),
        }
        match &searched[1] {
            LibraryNode::Comic(comic) => assert_eq!(comic.title, "Alpine"),
            LibraryNode::Folder(_) => panic!("expected comic"),
        }

        let unread = visible_nodes(
            &nodes,
            "",
            LibrarySort::UnreadFirst,
            Some(ReadStatus::Unread),
        );
        let unread_comics: Vec<_> = unread
            .iter()
            .filter_map(|node| match node {
                LibraryNode::Comic(comic) => Some(comic.title.as_str()),
                LibraryNode::Folder(_) => None,
            })
            .collect();
        assert_eq!(unread_comics, vec!["Zed"]);

        let az = visible_nodes(&nodes, "", LibrarySort::TitleAsc, None);
        let titles: Vec<_> = az
            .iter()
            .filter_map(|node| match node {
                LibraryNode::Comic(comic) => Some(comic.title.as_str()),
                LibraryNode::Folder(_) => None,
            })
            .collect();
        assert_eq!(titles, vec!["Alpine", "Beta", "Zed"]);
    }

    #[test]
    fn dialog_state_transitions() {
        let mut state = LibraryViewState::default();
        state.open_new_folder();
        assert_eq!(state.dialog, LibraryDialog::NewFolder);
        assert_eq!(state.input_target, InputTarget::NewFolder);
        state.new_folder_name = "Arc".into();
        state.cancel_dialog();
        assert_eq!(state.dialog, LibraryDialog::None);
        assert_eq!(state.new_folder_name, "");

        let book = comic(9, "Nemo", ReadStatus::Unread, None);
        state.open_move(&book, vec![(String::new(), "Library".into())]);
        match &state.dialog {
            LibraryDialog::Move(dialog) => {
                assert_eq!(dialog.comic_id, 9);
                assert_eq!(dialog.title, "Nemo");
            }
            other => panic!("expected move dialog, got {other:?}"),
        }
        state.open_trash("Nemo.cbz".into(), "Nemo".into());
        match &state.dialog {
            LibraryDialog::ConfirmTrash(dialog) => assert_eq!(dialog.title, "Nemo"),
            other => panic!("expected trash dialog, got {other:?}"),
        }
        state.cancel_dialog();
        assert_eq!(state.dialog, LibraryDialog::None);
        assert_eq!(state.input_target, InputTarget::Search);
    }

    #[test]
    fn card_menu_toggles_and_closes_with_dialogs() {
        let mut state = LibraryViewState::default();
        assert_eq!(state.open_card_menu, None);
        state.toggle_card_menu(4);
        assert_eq!(state.open_card_menu, Some(4));
        state.toggle_card_menu(4);
        assert_eq!(state.open_card_menu, None);
        state.toggle_card_menu(7);
        state.toggle_card_menu(9);
        assert_eq!(state.open_card_menu, Some(9));
        state.open_trash("Nemo.cbz".into(), "Nemo".into());
        assert_eq!(state.open_card_menu, None);
        state.toggle_card_menu(3);
        state.close_card_menu();
        assert_eq!(state.open_card_menu, None);
    }

    #[test]
    fn merge_keeps_empty_disk_folders() {
        let nodes = vec![folder("Series")];
        let disk = vec![FolderSummary {
            rel_path: "Empty".into(),
            name: "Empty".into(),
            item_count: 0,
            cover_comic_id: None,
            cover_rel_path: None,
            cover_fingerprint: None,
            cover_modified_at: None,
        }];
        let merged = merge_folder_nodes(nodes, disk);
        assert_eq!(merged.len(), 2);
    }

    #[test]
    fn progress_ratio_uses_one_based_page() {
        assert!((progress_ratio(0, Some(10)) - 0.1).abs() < f32::EPSILON);
        assert!((progress_ratio(9, Some(10)) - 1.0).abs() < f32::EPSILON);
        assert!((progress_ratio(0, None) - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn mark_read_unread_menu_visibility_matches_status() {
        assert_eq!(
            comic_read_actions(ReadStatus::Unread),
            ReadMenuActions {
                show_mark_read: true,
                show_mark_unread: false,
            }
        );
        assert_eq!(
            comic_read_actions(ReadStatus::Reading),
            ReadMenuActions {
                show_mark_read: true,
                show_mark_unread: true,
            }
        );
        assert_eq!(
            comic_read_actions(ReadStatus::Finished),
            ReadMenuActions {
                show_mark_read: false,
                show_mark_unread: true,
            }
        );
    }

    #[test]
    fn comic_info_metadata_formatting_and_search() {
        let mut book = comic(1, "Issue One", ReadStatus::Unread, None);
        assert_eq!(comic_card_subtitle(&book), None);
        assert_eq!(comic_list_metadata(&book), None);

        book.series = Some("Saga".into());
        book.issue_number = Some("1".into());
        book.writer = Some("Brian K. Vaughan".into());
        book.year = Some(2012);
        assert_eq!(comic_card_subtitle(&book).as_deref(), Some("Saga #1"));
        assert_eq!(
            comic_list_metadata(&book).as_deref(),
            Some("Saga #1 · Brian K. Vaughan · 2012")
        );

        let nodes = vec![LibraryNode::Comic(book)];
        assert_eq!(
            visible_nodes(&nodes, "vaughan", LibrarySort::Recent, None).len(),
            1
        );
        assert_eq!(
            visible_nodes(&nodes, "saga", LibrarySort::Recent, None).len(),
            1
        );
    }
}
