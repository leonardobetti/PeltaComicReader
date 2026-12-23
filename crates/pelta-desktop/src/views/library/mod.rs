//! Comic Library view-model, filtering helpers, and main view orchestration.

mod dialogs;
mod grid;
mod list;
mod toolbar;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use gpui::{
    div, prelude::*, px, rgb, Context, ExternalPaths, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled,
};
use pelta_core::{
    library::is_supported_comic, ComicRecord, FolderSummary, LibraryNode, LibrarySort, ReadStatus,
};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::LibraryLayout;
use crate::theme::ThemePalette;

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
    /// Move one comic into another folder.
    Move(MoveDialog),
    /// Confirm sending a comic to the system Trash.
    ConfirmTrash(ConfirmTrashDialog),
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
        }
    }
}

impl LibraryViewState {
    /// Open the New Folder dialog and focus its name field.
    pub(crate) fn open_new_folder(&mut self) {
        self.dialog = LibraryDialog::NewFolder;
        self.new_folder_name.clear();
        self.input_target = InputTarget::NewFolder;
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
    }

    /// Open the Trash confirmation for `rel_path`.
    pub(crate) fn open_trash(&mut self, rel_path: String, title: String) {
        self.dialog = LibraryDialog::ConfirmTrash(ConfirmTrashDialog { rel_path, title });
        self.input_target = InputTarget::None;
    }

    /// Close any open dialog and return typing to the search box.
    pub(crate) fn cancel_dialog(&mut self) {
        self.dialog = LibraryDialog::None;
        self.new_folder_name.clear();
        self.input_target = InputTarget::Search;
    }

    /// Apply a toolbar sort / filter pill.
    pub(crate) fn apply_pill(&mut self, pill: BrowsePill) {
        match pill {
            BrowsePill::Recent => {
                self.sort = LibrarySort::Recent;
                self.filter.status = None;
            }
            BrowsePill::TitleAsc => {
                self.sort = LibrarySort::TitleAsc;
                self.filter.status = None;
            }
            BrowsePill::InProgress => {
                self.sort = LibrarySort::InProgress;
                self.filter.status = Some(ReadStatus::Reading);
            }
            BrowsePill::Unread => {
                self.sort = LibrarySort::UnreadFirst;
                self.filter.status = Some(ReadStatus::Unread);
            }
        }
    }

    /// Currently selected browse pill.
    pub(crate) fn active_pill(&self) -> BrowsePill {
        match (self.sort, self.filter.status) {
            (_, Some(ReadStatus::Reading)) => BrowsePill::InProgress,
            (_, Some(ReadStatus::Unread)) => BrowsePill::Unread,
            (LibrarySort::TitleAsc | LibrarySort::TitleDesc, _) => BrowsePill::TitleAsc,
            _ => BrowsePill::Recent,
        }
    }

    /// Mutable access to the text buffer for the active input.
    pub(crate) fn active_text_mut(&mut self) -> Option<&mut String> {
        match self.input_target {
            InputTarget::None => None,
            InputTarget::Search => Some(&mut self.search_query),
            InputTarget::NewFolder => Some(&mut self.new_folder_name),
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
            InputTarget::MoveFolder => match &self.dialog {
                LibraryDialog::Move(dialog) => Some(dialog.new_folder.as_str()),
                _ => None,
            },
        }
    }
}

/// Toolbar sort / filter pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BrowsePill {
    /// Recently read / added.
    Recent,
    /// Title A to Z.
    TitleAsc,
    /// Currently reading.
    InProgress,
    /// Never opened.
    Unread,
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

/// Filter continue-reading comics by the live search query.
pub(crate) fn visible_continue_reading(comics: &[ComicRecord], query: &str) -> Vec<ComicRecord> {
    let needle = query.trim().to_lowercase();
    comics
        .iter()
        .filter(|comic| needle.is_empty() || comic.title.to_lowercase().contains(&needle))
        .cloned()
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

/// 1-based page label for a comic card badge.
pub(crate) fn page_badge(
    lang: crate::prefs::Language,
    status: ReadStatus,
    current_page: u32,
    page_count: Option<u32>,
) -> String {
    match status {
        ReadStatus::Unread => t(lang, Key::LibraryUnread).to_owned(),
        ReadStatus::Finished => t(lang, Key::LibraryDone).to_owned(),
        ReadStatus::Reading => match page_count {
            Some(count) if count > 0 => format!(
                "{} {}/{}",
                t(lang, Key::LibraryPagePrefix),
                current_page.saturating_add(1),
                count
            ),
            _ => t(lang, Key::LibraryReading).to_owned(),
        },
    }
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
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let layout = app.prefs.library_layout;
    let has_root = app.library.is_some();
    let show_continue = app.show_continue;
    let visible = if show_continue {
        visible_continue_reading(
            &app.library_view.continue_reading,
            &app.library_view.search_query,
        )
        .into_iter()
        .map(LibraryNode::Comic)
        .collect::<Vec<_>>()
    } else {
        visible_nodes(
            &app.library_view.nodes,
            &app.library_view.search_query,
            app.library_view.sort,
            app.library_view.filter.status,
        )
    };
    let empty = visible.is_empty();
    let scanning = app.library_view.is_scanning;
    let banner = app
        .library_view
        .status_banner
        .clone()
        .or_else(|| app.status.clone());

    let mut body = div()
        .id("library-body")
        .flex_1()
        .overflow_y_scroll()
        .px(px(24.0))
        .pb(px(24.0));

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
        let title = if show_continue {
            t(lang, Key::LibraryContinueEmpty)
        } else if !app.library_view.search_query.trim().is_empty() {
            t(lang, Key::LibraryNoMatches)
        } else {
            t(lang, Key::LibraryEmptyTitle)
        };
        let detail = if show_continue {
            t(lang, Key::LibraryContinuePlaceholder)
        } else {
            t(lang, Key::LibraryEmptyBody)
        };
        let actions = if show_continue {
            EmptyActions::Hide
        } else {
            EmptyActions::Show
        };
        body = body.child(empty_state(palette, lang, title, detail, actions, cx));
    } else if layout == LibraryLayout::Grid {
        body = body.child(grid::render(app, palette, &visible, cx));
    } else {
        body = body.child(list::render(app, palette, &visible, cx));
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
        .child(toolbar::render(app, palette, cx))
        .when(scanning, |el| {
            el.child(
                div()
                    .px(px(24.0))
                    .pb(px(8.0))
                    .text_sm()
                    .text_color(rgb(palette.accent))
                    .child(t(lang, Key::LibraryScanning)),
            )
        })
        .when_some(banner, |el, status| {
            el.child(
                div()
                    .px(px(24.0))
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
    /// Hide the call-to-action buttons.
    Hide,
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
                .text_xl()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(div().text_color(rgb(palette.text_muted)).child(body))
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
    fn browse_pills_update_sort_and_filter() {
        let mut state = LibraryViewState::default();
        state.apply_pill(BrowsePill::TitleAsc);
        assert_eq!(state.sort, LibrarySort::TitleAsc);
        assert_eq!(state.active_pill(), BrowsePill::TitleAsc);
        state.apply_pill(BrowsePill::InProgress);
        assert_eq!(state.filter.status, Some(ReadStatus::Reading));
        assert_eq!(state.active_pill(), BrowsePill::InProgress);
        state.apply_pill(BrowsePill::Unread);
        assert_eq!(state.filter.status, Some(ReadStatus::Unread));
        state.apply_pill(BrowsePill::Recent);
        assert_eq!(state.sort, LibrarySort::Recent);
        assert_eq!(state.filter.status, None);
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
}
