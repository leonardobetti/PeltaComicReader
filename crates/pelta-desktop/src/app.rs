//! Root GPUI view and frozen navigation / settings bus.

use std::fs;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, EntityInputHandler, FocusHandle,
    FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, PathPromptOptions,
    Pixels, Point, QuitMode, Render, SharedString, StatefulInteractiveElement, Styled, TaskExt,
    UTF16Selection, Window, WindowBounds, WindowOptions,
};
use gpui_platform::application;
use pelta_core::{
    library::is_supported_comic, AppSettings, ComicRecord, Library, LibraryConfig, LibraryFilter,
    LibraryNode, LibrarySort,
};

use crate::i18n::{t, Key};
use crate::nav::{sidebar_visible, AppRoute, CliArgs, ComicSource, SettingsSection};
use crate::prefs::{default_library_suggestion, DesktopPrefs, LibraryLayout};
use crate::theme::{palette_for, ThemePalette};
use crate::views::library::{
    collect_sidebar_folders, disk_child_folders, merge_folder_nodes, move_folder_choices,
    supported_comic_paths, BrowsePill, InputTarget, LibraryDialog, LibraryViewState,
};
use crate::views::{library, onboarding, sidebar};

/// When a folder picker result should reopen the library store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FolderPick {
    /// Onboarding only stores the path.
    Onboarding,
    /// Persist, reopen, and scan immediately.
    ReopenNow,
}

/// Root application state owned by the GPUI window.
pub(crate) struct PeltaApp {
    /// Desktop prefs snapshot.
    pub(crate) prefs: DesktopPrefs,
    /// Core reading / image settings snapshot.
    pub(crate) settings: AppSettings,
    /// Open library handle, if a root folder is configured.
    pub(crate) library: Option<Arc<Library>>,
    /// Current route.
    pub(crate) route: AppRoute,
    /// Prefs file path.
    prefs_path: Option<PathBuf>,
    /// True after the user skipped folder selection during onboarding.
    pub(crate) folder_skipped: bool,
    /// Continue Reading placeholder is showing.
    pub(crate) show_continue: bool,
    /// Last recoverable error, shown in the workspace.
    pub(crate) status: Option<String>,
    /// Library browser state.
    pub(crate) library_view: LibraryViewState,
    search_focus: Option<FocusHandle>,
    dialog_focus: Option<FocusHandle>,
    scan_generation: u64,
}

impl PeltaApp {
    fn new(
        prefs: DesktopPrefs,
        settings: AppSettings,
        route: AppRoute,
        prefs_path: Option<PathBuf>,
    ) -> Self {
        let mut app = Self {
            prefs,
            settings,
            library: None,
            route,
            prefs_path,
            folder_skipped: false,
            show_continue: false,
            status: None,
            library_view: LibraryViewState::default(),
            search_focus: None,
            dialog_focus: None,
            scan_generation: 0,
        };
        app.open_library_handle();
        app
    }

    fn persist_prefs(&mut self) {
        let Some(path) = &self.prefs_path else {
            return;
        };
        if let Err(err) = self.prefs.save_to_path(path) {
            self.status = Some(err.to_string());
        }
    }

    fn open_library_handle(&mut self) {
        let Some(root) = self.prefs.library_root.clone() else {
            self.library = None;
            self.library_view = LibraryViewState::default();
            return;
        };
        match LibraryConfig::new(&root).and_then(Library::open) {
            Ok(library) => {
                self.library = Some(Arc::new(library));
                self.library_view.listed = false;
            }
            Err(err) => {
                self.library = None;
                self.status = Some(err.to_string());
            }
        }
    }

    fn ensure_focus_handles(&mut self, cx: &mut Context<'_, Self>) {
        if self.search_focus.is_none() {
            self.search_focus = Some(cx.focus_handle());
        }
        if self.dialog_focus.is_none() {
            self.dialog_focus = Some(cx.focus_handle());
        }
    }

    /// Focus handle for the toolbar search box.
    pub(crate) fn search_focus(&self, cx: &mut Context<'_, Self>) -> FocusHandle {
        self.search_focus
            .clone()
            .unwrap_or_else(|| cx.focus_handle())
    }

    /// Focus handle for dialog text fields.
    pub(crate) fn dialog_focus(&self, cx: &mut Context<'_, Self>) -> FocusHandle {
        self.dialog_focus
            .clone()
            .unwrap_or_else(|| cx.focus_handle())
    }

    /// Absolute path of a library comic.
    pub(crate) fn comic_abs_path(&self, comic: &ComicRecord) -> PathBuf {
        self.library.as_ref().map_or_else(
            || PathBuf::from(&comic.rel_path),
            |library| library.config().root_dir.join(&comic.rel_path),
        )
    }

    pub(crate) fn choose_library_folder(&mut self, cx: &mut Context<'_, Self>) {
        self.prompt_library_folder(FolderPick::Onboarding, cx);
    }

    /// Choose a library folder after onboarding and reopen the store.
    pub(crate) fn choose_library_folder_now(&mut self, cx: &mut Context<'_, Self>) {
        self.prompt_library_folder(FolderPick::ReopenNow, cx);
    }

    fn prompt_library_folder(&mut self, pick: FolderPick, cx: &mut Context<'_, Self>) {
        let prompt = t(self.prefs.language, Key::OnboardingChooseFolder);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(SharedString::from(prompt)),
        });
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let Some(path) = picked else {
                return;
            };
            this.update(cx, |app, cx| {
                app.prefs.library_root = Some(path);
                app.folder_skipped = false;
                if pick == FolderPick::ReopenNow {
                    if let Some(root) = &app.prefs.library_root {
                        if let Err(err) = fs::create_dir_all(root) {
                            app.status = Some(err.to_string());
                        }
                    }
                    app.persist_prefs();
                    app.open_library_handle();
                    app.start_library_refresh(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn skip_library_folder(&mut self, cx: &mut Context<'_, Self>) {
        self.prefs.library_root = None;
        self.folder_skipped = true;
        cx.notify();
    }

    pub(crate) fn set_library_layout(&mut self, layout: LibraryLayout, cx: &mut Context<'_, Self>) {
        self.prefs.library_layout = layout;
        cx.notify();
    }

    /// Persist the Grid / List toggle from the library toolbar.
    pub(crate) fn persist_library_layout(
        &mut self,
        layout: LibraryLayout,
        cx: &mut Context<'_, Self>,
    ) {
        self.prefs.library_layout = layout;
        self.persist_prefs();
        cx.notify();
    }

    pub(crate) fn finish_onboarding(&mut self, cx: &mut Context<'_, Self>) {
        if self.prefs.library_root.is_none() && !self.folder_skipped {
            self.prefs.library_root = Some(default_library_suggestion());
        }
        if let Some(root) = &self.prefs.library_root {
            if let Err(err) = fs::create_dir_all(root) {
                self.status = Some(err.to_string());
            }
        }
        self.prefs.onboarding_completed = true;
        self.persist_prefs();
        self.open_library_handle();
        self.route = AppRoute::Library { folder: None };
        self.show_continue = false;
        self.library_view.folder_rel_path.clear();
        self.start_library_refresh(cx);
        cx.notify();
    }

    pub(crate) fn show_library(&mut self, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Library { folder: None };
        self.show_continue = false;
        self.library_view.folder_rel_path.clear();
        self.reload_listing();
        cx.notify();
    }

    pub(crate) fn show_folder(&mut self, folder: String, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Library {
            folder: Some(folder.clone()),
        };
        self.show_continue = false;
        self.library_view.folder_rel_path = folder;
        self.reload_listing();
        cx.notify();
    }

    pub(crate) fn show_continue_reading(&mut self, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Library { folder: None };
        self.show_continue = true;
        cx.notify();
    }

    pub(crate) fn show_settings(&mut self, section: SettingsSection, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Settings(section);
        self.show_continue = false;
        cx.notify();
    }

    pub(crate) fn open_library_comic(
        &mut self,
        comic_id: i64,
        path: PathBuf,
        cx: &mut Context<'_, Self>,
    ) {
        self.route = AppRoute::Reader(ComicSource::Library { comic_id, path });
        self.show_continue = false;
        cx.notify();
    }

    pub(crate) fn open_file(&mut self, cx: &mut Context<'_, Self>) {
        let prompt = t(self.prefs.language, Key::SidebarOpenFile);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(prompt)),
        });
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let Some(path) = picked else {
                return;
            };
            this.update(cx, |app, cx| {
                app.route = AppRoute::Reader(ComicSource::Standalone(path));
                app.show_continue = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Prompt for comic files and copy them into the current folder.
    pub(crate) fn add_comics(&mut self, cx: &mut Context<'_, Self>) {
        if self.library.is_none() {
            self.choose_library_folder_now(cx);
            return;
        }
        let prompt = t(self.prefs.language, Key::LibraryAddComics);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(SharedString::from(prompt)),
        });
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(paths))) => paths,
                _ => Vec::new(),
            };
            if picked.is_empty() {
                return;
            }
            this.update(cx, |app, cx| {
                app.ingest_comic_paths(picked, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Copy dropped comic archives into the current folder.
    pub(crate) fn add_dropped_comics(&mut self, paths: &[PathBuf], cx: &mut Context<'_, Self>) {
        let comics = supported_comic_paths(paths);
        if comics.is_empty() {
            return;
        }
        self.ingest_comic_paths(comics, cx);
    }

    fn ingest_comic_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<'_, Self>) {
        let Some(library) = self.library.clone() else {
            return;
        };
        let folder = self.library_view.folder_rel_path.clone();
        let filtered: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| is_supported_comic(path))
            .collect();
        if filtered.is_empty() {
            self.library_view.status_banner =
                Some(t(self.prefs.language, Key::LibraryNoSupportedFiles).to_owned());
            cx.notify();
            return;
        }
        self.library_view.is_scanning = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.add_files(&folder, &filtered) })
                .await;
            this.update(cx, |app, cx| {
                if let Err(err) = result {
                    app.library_view.status_banner = Some(err.to_string());
                    app.library_view.is_scanning = false;
                    cx.notify();
                    return;
                }
                app.start_library_refresh(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Manual rescan from the toolbar.
    pub(crate) fn rescan_library(&mut self, cx: &mut Context<'_, Self>) {
        self.start_library_refresh(cx);
    }

    fn start_library_refresh(&mut self, cx: &mut Context<'_, Self>) {
        let Some(library) = self.library.clone() else {
            return;
        };
        self.scan_generation = self.scan_generation.saturating_add(1);
        let generation = self.scan_generation;
        self.library_view.is_scanning = true;
        self.library_view.status_banner = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let scan_library = Arc::clone(&library);
            let scan = cx
                .background_spawn(async move { scan_library.scan() })
                .await;
            this.update(cx, |app, cx| {
                if app.scan_generation != generation {
                    return;
                }
                match scan {
                    Ok(_) => {
                        app.reload_listing();
                        app.spawn_thumb_jobs(cx);
                    }
                    Err(err) => {
                        app.library_view.status_banner = Some(err.to_string());
                    }
                }
                app.library_view.is_scanning = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn reload_listing(&mut self) {
        let Some(library) = self.library.clone() else {
            self.library_view.nodes.clear();
            self.library_view.continue_reading.clear();
            self.library_view.sidebar_folders.clear();
            return;
        };
        let folder = self.library_view.folder_rel_path.clone();
        match library.list_nodes_in_folder(&folder, &LibraryFilter::default(), LibrarySort::Recent)
        {
            Ok(nodes) => {
                let disk = disk_child_folders(&library.config().root_dir, &folder);
                self.library_view.nodes = merge_folder_nodes(nodes, disk);
            }
            Err(err) => {
                self.library_view.status_banner = Some(err.to_string());
            }
        }
        match library.continue_reading(24) {
            Ok(comics) => self.library_view.continue_reading = comics,
            Err(err) => self.library_view.status_banner = Some(err.to_string()),
        }
        self.library_view.sidebar_folders = collect_sidebar_folders(&library.config().root_dir);
        self.library_view.listed = true;
        self.hydrate_cached_thumbs();
    }

    fn hydrate_cached_thumbs(&mut self) {
        let Some(library) = &self.library else {
            return;
        };
        let mut comics = Vec::new();
        for node in &self.library_view.nodes {
            match node {
                LibraryNode::Comic(comic) => comics.push(comic.clone()),
                LibraryNode::Folder(folder) => {
                    if let Some(id) = folder.cover_comic_id {
                        if let Ok(Some(comic)) = library.get_comic(id) {
                            comics.push(comic);
                        }
                    }
                }
            }
        }
        comics.extend(self.library_view.continue_reading.iter().cloned());
        for comic in comics {
            if let Some(path) = library.get_cached_thumb(&comic) {
                self.library_view.thumb_paths.insert(comic.id, path);
            }
        }
    }

    fn spawn_thumb_jobs(&mut self, cx: &mut Context<'_, Self>) {
        let Some(library) = self.library.clone() else {
            return;
        };
        let mut comics = Vec::new();
        for node in &self.library_view.nodes {
            match node {
                LibraryNode::Comic(comic) => comics.push(comic.clone()),
                LibraryNode::Folder(folder) => {
                    if let Some(id) = folder.cover_comic_id {
                        if let Ok(Some(comic)) = library.get_comic(id) {
                            comics.push(comic);
                        }
                    }
                }
            }
        }
        comics.extend(self.library_view.continue_reading.iter().cloned());
        comics.retain(|comic| !self.library_view.thumb_paths.contains_key(&comic.id));
        if comics.is_empty() {
            return;
        }
        let generation = self.scan_generation;
        cx.spawn(async move |this, cx| {
            let thumbs = cx
                .background_spawn(async move {
                    let mut ready = Vec::new();
                    for comic in comics {
                        if let Ok(path) = library.ensure_thumb(&comic) {
                            ready.push((comic.id, path));
                        }
                    }
                    ready
                })
                .await;
            this.update(cx, |app, cx| {
                if app.scan_generation != generation {
                    return;
                }
                for (id, path) in thumbs {
                    app.library_view.thumb_paths.insert(id, path);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Apply a sort / filter pill.
    pub(crate) fn apply_library_pill(&mut self, pill: BrowsePill, cx: &mut Context<'_, Self>) {
        self.library_view.apply_pill(pill);
        cx.notify();
    }

    /// Focus the search field.
    pub(crate) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.ensure_focus_handles(cx);
        self.library_view.input_target = InputTarget::Search;
        if let Some(handle) = &self.search_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Open the New Folder dialog.
    pub(crate) fn open_new_folder_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.library.is_none() {
            self.choose_library_folder_now(cx);
            return;
        }
        self.library_view.open_new_folder();
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Focus the dialog text field.
    pub(crate) fn focus_dialog_input(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.library_view.input_target = InputTarget::NewFolder;
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Focus the Move dialog custom-folder field.
    pub(crate) fn focus_move_input(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.library_view.input_target = InputTarget::MoveFolder;
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Open the Move dialog for a comic.
    pub(crate) fn open_move_dialog(
        &mut self,
        comic_id: i64,
        rel_path: String,
        title: String,
        cx: &mut Context<'_, Self>,
    ) {
        let comic = ComicRecord {
            id: comic_id,
            rel_path,
            title,
            format: String::new(),
            file_size: 0,
            modified_at: 0,
            fingerprint: String::new(),
            page_count: None,
            current_page: 0,
            status: pelta_core::ReadStatus::Unread,
            last_read_at: None,
            added_at: 0,
        };
        let folders = move_folder_choices(
            t(self.prefs.language, Key::SidebarLibrary),
            &self.library_view.sidebar_folders,
        );
        self.library_view.open_move(&comic, folders);
        cx.notify();
    }

    /// Select a destination folder in the Move dialog.
    pub(crate) fn select_move_destination(&mut self, dest: String, cx: &mut Context<'_, Self>) {
        if let LibraryDialog::Move(dialog) = &mut self.library_view.dialog {
            dialog.dest_rel = dest;
            dialog.new_folder.clear();
        }
        cx.notify();
    }

    /// Open the Trash confirmation dialog.
    pub(crate) fn open_trash_dialog(
        &mut self,
        rel_path: String,
        title: String,
        cx: &mut Context<'_, Self>,
    ) {
        self.library_view.open_trash(rel_path, title);
        cx.notify();
    }

    /// Close the active library dialog.
    pub(crate) fn cancel_library_dialog(&mut self, cx: &mut Context<'_, Self>) {
        self.library_view.cancel_dialog();
        cx.notify();
    }

    /// Create the folder named in the New Folder dialog.
    pub(crate) fn confirm_new_folder(&mut self, cx: &mut Context<'_, Self>) {
        let name = self.library_view.new_folder_name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let Some(library) = self.library.clone() else {
            return;
        };
        let parent = self.library_view.folder_rel_path.clone();
        self.library_view.cancel_dialog();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.create_folder(&parent, &name) })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(_) => app.start_library_refresh(cx),
                Err(err) => {
                    app.library_view.status_banner = Some(err.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Move the comic selected in the Move dialog.
    pub(crate) fn confirm_move(&mut self, cx: &mut Context<'_, Self>) {
        let LibraryDialog::Move(dialog) = self.library_view.dialog.clone() else {
            return;
        };
        let Some(library) = self.library.clone() else {
            return;
        };
        let parent = self.library_view.folder_rel_path.clone();
        let new_folder = dialog.new_folder.trim().to_owned();
        let dest = dialog.dest_rel.clone();
        let src = dialog.rel_path;
        self.library_view.cancel_dialog();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let dest_rel = if new_folder.is_empty() {
                        dest
                    } else {
                        library.create_folder(&parent, &new_folder)?;
                        if parent.is_empty() {
                            new_folder
                        } else {
                            format!("{parent}/{new_folder}")
                        }
                    };
                    library.move_item(&src, &dest_rel)
                })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(_) => app.start_library_refresh(cx),
                Err(err) => {
                    app.library_view.status_banner = Some(err.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Send the comic selected in the Trash dialog to the system Trash.
    pub(crate) fn confirm_trash(&mut self, cx: &mut Context<'_, Self>) {
        let LibraryDialog::ConfirmTrash(dialog) = self.library_view.dialog.clone() else {
            return;
        };
        let Some(library) = self.library.clone() else {
            return;
        };
        let rel = dialog.rel_path;
        self.library_view.cancel_dialog();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.remove_item(&rel) })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(()) => app.start_library_refresh(cx),
                Err(err) => {
                    app.library_view.status_banner = Some(format!(
                        "{} {err}",
                        t(app.prefs.language, Key::LibraryTrashFailed)
                    ));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Handle control keys for the active library text field.
    pub(crate) fn on_library_key(&mut self, event: &KeyDownEvent, cx: &mut Context<'_, Self>) {
        match event.keystroke.key.as_str() {
            "backspace" => {
                if let Some(text) = self.library_view.active_text_mut() {
                    text.pop();
                    self.sync_search_filter();
                    cx.notify();
                }
            }
            "escape" => {
                if self.library_view.dialog != LibraryDialog::None {
                    self.cancel_library_dialog(cx);
                } else {
                    self.library_view.search_query.clear();
                    self.sync_search_filter();
                    cx.notify();
                }
            }
            "enter" if self.library_view.dialog == LibraryDialog::NewFolder => {
                self.confirm_new_folder(cx);
            }
            _ => {}
        }
    }

    fn sync_search_filter(&mut self) {
        let query = self.library_view.search_query.trim();
        self.library_view.filter.query = if query.is_empty() {
            None
        } else {
            Some(query.to_owned())
        };
    }

    fn palette(&self, cx: &App) -> ThemePalette {
        palette_for(&self.prefs, cx.window_appearance())
    }
}

impl EntityInputHandler for PeltaApp {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<String> {
        let text = self.library_view.active_text()?;
        let start = utf16_to_byte(text, range_utf16.start);
        let end = utf16_to_byte(text, range_utf16.end);
        *adjusted_range = Some(byte_to_utf16(text, start)..byte_to_utf16(text, end));
        Some(text.get(start..end)?.to_owned())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<UTF16Selection> {
        let text = self.library_view.active_text()?;
        let caret = byte_to_utf16(text, text.len());
        Some(UTF16Selection {
            range: caret..caret,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) {}

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(buffer) = self.library_view.active_text_mut() else {
            return;
        };
        if let Some(range) = range {
            let start = utf16_to_byte(buffer, range.start);
            let end = utf16_to_byte(buffer, range.end);
            buffer.replace_range(start..end, text);
        } else {
            buffer.push_str(text);
        }
        self.sync_search_filter();
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.replace_text_in_range(range, new_text, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<usize> {
        self.library_view
            .active_text()
            .map(|text| byte_to_utf16(text, text.len()))
    }

    fn accepts_text_input(&self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> bool {
        self.library_view.input_target != InputTarget::None
    }
}

fn utf16_to_byte(text: &str, utf16_idx: usize) -> usize {
    let mut seen = 0;
    for (byte, ch) in text.char_indices() {
        if seen >= utf16_idx {
            return byte;
        }
        seen += ch.len_utf16();
    }
    text.len()
}

fn byte_to_utf16(text: &str, byte_idx: usize) -> usize {
    text.get(..byte_idx).map_or_else(
        || text.encode_utf16().count(),
        |slice| slice.encode_utf16().count(),
    )
}

impl Render for PeltaApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.ensure_focus_handles(cx);
        if self.library.is_some() && !self.library_view.listed && !self.library_view.is_scanning {
            self.start_library_refresh(cx);
        }
        let palette = self.palette(cx);
        let lang = self.prefs.language;
        let route = self.route.clone();
        let show_sidebar = sidebar_visible(&route);

        div()
            .id("pelta-root")
            .size_full()
            .flex()
            .bg(rgb(palette.bg))
            .text_color(rgb(palette.text))
            .when(show_sidebar, |el| {
                el.child(sidebar::render(self, palette, cx))
            })
            .child(div().flex_1().h_full().child(match route {
                AppRoute::Onboarding => onboarding::render(self, palette, cx).into_any_element(),
                AppRoute::Library { .. } => library::render(self, palette, cx).into_any_element(),
                AppRoute::Reader(source) => {
                    reader_panel(self, palette, lang, &source, cx).into_any_element()
                }
                AppRoute::Settings(section) => {
                    settings_panel(self, palette, lang, section, cx).into_any_element()
                }
            }))
    }
}

fn reader_panel(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    source: &ComicSource,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let path = match source {
        ComicSource::Library { path, .. } | ComicSource::Standalone(path) => {
            path.display().to_string()
        }
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .p(px(32.0))
        .gap(px(16.0))
        .child(
            div()
                .id("reader-back")
                .cursor_pointer()
                .text_color(rgb(palette.accent))
                .on_click(cx.listener(|this, _, _, cx| this.show_library(cx)))
                .child(t(lang, Key::ReaderBack)),
        )
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::ReaderTitle)),
        )
        .child(
            div()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::ReaderPlaceholder)),
        )
        .child(div().child(path))
        .when_some(app.status.clone(), |el, status| {
            el.child(div().text_color(rgb(palette.danger)).child(status))
        })
}

fn settings_panel(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    section: SettingsSection,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let section_label = match section {
        SettingsSection::General => t(lang, Key::SettingsGeneral),
        SettingsSection::Reading => t(lang, Key::SettingsReading),
        SettingsSection::Image => t(lang, Key::SettingsImage),
        SettingsSection::Appearance => t(lang, Key::SettingsAppearance),
        SettingsSection::Updates => t(lang, Key::SettingsUpdates),
    };
    let snapshot = format!(
        "{:?} / {:?} / {:?}",
        app.settings.reading.mode, app.settings.reading.direction, app.settings.reading.fit
    );
    let mut root = div()
        .size_full()
        .flex()
        .flex_col()
        .p(px(32.0))
        .gap(px(12.0))
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::SettingsTitle)),
        )
        .child(div().text_color(rgb(palette.accent)).child(section_label))
        .child(
            div()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SettingsPlaceholder)),
        )
        .child(div().text_color(rgb(palette.text_muted)).child(snapshot));

    for (id, label, target) in [
        (
            "settings-general",
            t(lang, Key::SettingsGeneral),
            SettingsSection::General,
        ),
        (
            "settings-reading",
            t(lang, Key::SettingsReading),
            SettingsSection::Reading,
        ),
        (
            "settings-image",
            t(lang, Key::SettingsImage),
            SettingsSection::Image,
        ),
        (
            "settings-appearance",
            t(lang, Key::SettingsAppearance),
            SettingsSection::Appearance,
        ),
        (
            "settings-updates",
            t(lang, Key::SettingsUpdates),
            SettingsSection::Updates,
        ),
    ] {
        root = root.child(
            div()
                .id(id)
                .cursor_pointer()
                .text_color(rgb(palette.accent))
                .on_click(cx.listener(move |this, _, _, cx| this.show_settings(target, cx)))
                .child(label),
        );
    }
    root
}

/// Open the main window and run the GPUI event loop.
pub(crate) fn run(prefs: DesktopPrefs, settings: AppSettings, cli: &CliArgs) {
    let route = crate::nav::initial_route(&prefs, cli);
    let prefs_path = DesktopPrefs::default_prefs_path();
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1100.0), px(720.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some(SharedString::from("Pelta")),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |_, cx| {
                    cx.new(|_| {
                        PeltaApp::new(
                            prefs.clone(),
                            settings.clone(),
                            route.clone(),
                            prefs_path.clone(),
                        )
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav::{ComicSource, SettingsSection};
    use pelta_core::ReadingDirection;
    use std::path::PathBuf;

    #[test]
    fn frozen_bus_variants_and_settings_snapshot() {
        let source = ComicSource::Library {
            comic_id: 7,
            path: PathBuf::from("/tmp/book.cbz"),
        };
        assert!(matches!(source, ComicSource::Library { comic_id: 7, .. }));
        for section in [
            SettingsSection::General,
            SettingsSection::Reading,
            SettingsSection::Image,
            SettingsSection::Appearance,
            SettingsSection::Updates,
        ] {
            let _ = section;
        }
        let settings = AppSettings::default();
        assert_eq!(settings.reading.direction, ReadingDirection::LeftToRight);
        let app = PeltaApp::new(
            crate::prefs::DesktopPrefs::default(),
            settings,
            crate::nav::AppRoute::Library { folder: None },
            None,
        );
        assert_eq!(
            app.settings.reading.direction,
            ReadingDirection::LeftToRight
        );
    }

    #[test]
    fn utf16_round_trip_for_accented_text() {
        let text = "ação";
        assert_eq!(utf16_to_byte(text, 0), 0);
        let bytes = utf16_to_byte(text, 4);
        assert_eq!(bytes, text.len());
        assert_eq!(byte_to_utf16(text, text.len()), 4);
    }
}
