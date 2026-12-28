//! Root GPUI view and frozen navigation / settings bus.

use std::fs;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    actions, div, prelude::*, px, rgb, size, App, Bounds, Context, EntityInputHandler, FocusHandle,
    InteractiveElement, IntoElement, KeyBinding, KeyDownEvent, Menu, MenuItem, ParentElement,
    PathPromptOptions, Pixels, Point, Priority, QuitMode, Render, SharedString, Styled,
    Subscription, SystemMenuType, TaskExt, UTF16Selection, Window, WindowBounds, WindowOptions,
};

actions!(pelta, [AppQuit]);
use gpui_platform::application;
use pelta_core::{
    library::is_supported_comic, AppSettings, ComicRecord, Library, LibraryConfig, LibraryFilter,
    LibraryNode, LibrarySort,
};

use crate::i18n::{t, Key};
use crate::nav::{sidebar_visible, AppRoute, CliArgs, ComicSource, SettingsSection};
use crate::prefs::{
    default_library_suggestion, DesktopPrefs, Keybindings, Language, LibraryLayout, NamedAccent,
    SavedWindowBounds, ShortcutAction, ThemeMode,
};
use crate::theme::{palette_for, ThemePalette};
use crate::updates::{self, UpdateStatus};
use crate::views::library::{
    collect_sidebar_folders, disk_child_folders, merge_folder_nodes, move_folder_choices,
    supported_comic_paths, InputTarget, LibraryDialog, LibraryViewState, RenameTarget,
};
use crate::views::reader::{self, HudVisibility, LoadStatus, ReaderSession};
use crate::views::{library, onboarding, settings, sidebar};

/// Minimum elapsed time between automatic window-focus warm rescans.
const FOCUS_RESCAN_DEBOUNCE: Duration = Duration::from_secs(2);

/// Whether a library scan should display the scanning banner in the toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScanMode {
    /// Manual or first-load scan: show toolbar indicator and always refresh.
    Visible,
    /// Window-focus warm rescan: stay silent unless files or folders changed.
    Silent,
}

/// Whether the main window is currently focused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowFocus {
    /// Window gained focus.
    Active,
    /// Window lost focus.
    Inactive,
}

/// Whether a library store is currently open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibraryPresence {
    /// A library root is configured and open.
    Open,
    /// No library folder is open.
    Unconfigured,
}

/// Whether a library scan is already running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScanActivity {
    /// No scan is in flight.
    Idle,
    /// A visible or silent scan is running.
    Busy,
}

/// Whether a window-focus event should kick off a silent warm library scan.
fn should_focus_rescan(
    focus: WindowFocus,
    route: &AppRoute,
    library: LibraryPresence,
    activity: ScanActivity,
    last_scan: Option<Instant>,
    now: Instant,
) -> bool {
    if focus != WindowFocus::Active
        || library != LibraryPresence::Open
        || activity != ScanActivity::Idle
    {
        return false;
    }
    if !matches!(route, AppRoute::Library { .. }) {
        return false;
    }
    last_scan.is_none_or(|prev| now.duration_since(prev) >= FOCUS_RESCAN_DEBOUNCE)
}

/// When a folder picker result should reopen the library store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FolderPick {
    /// Onboarding only stores the path.
    Onboarding,
    /// Persist, reopen, and scan immediately.
    ReopenNow,
}

/// Confirmation state for clearing the cover cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CacheClearPrompt {
    /// Waiting for the first click.
    Idle,
    /// Waiting for confirm or cancel.
    Confirming,
}

/// How the reader HUD is currently being held open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HudInteraction {
    /// Not pinned; auto-hide timer is not armed.
    Idle,
    /// Shown via edge hover and now waiting for auto-hide after leaving the edge.
    HoverHideArmed,
    /// Explicitly toggled open via center click or keyboard shortcut.
    Pinned,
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
    /// True while the interface language dropdown menu is open.
    pub(crate) language_dropdown_open: bool,
    /// Shortcut currently waiting for a new key press in Settings → Keyboard.
    pub(crate) recording_shortcut: Option<ShortcutAction>,
    /// Last recoverable error, shown in the workspace.
    pub(crate) status: Option<String>,
    /// Library browser state.
    pub(crate) library_view: LibraryViewState,
    search_focus: Option<FocusHandle>,
    dialog_focus: Option<FocusHandle>,
    library_focus: Option<FocusHandle>,
    settings_focus: Option<FocusHandle>,
    scan_generation: u64,
    /// Last completed (or started) library scan time for focus-rescan debouncing.
    last_library_scan: Option<Instant>,
    /// True while a silent focus warm-rescan is running in the background.
    silent_scan_in_flight: bool,
    /// Window-activation observer subscriptions kept alive for the window lifetime.
    subscriptions: Vec<Subscription>,
    /// Active reader session, if the Reader route is open.
    pub(crate) reader: Option<ReaderSession>,
    reader_focus: Option<FocusHandle>,
    reader_generation: u64,
    /// Token for debounced viewport / zoom raster reloads.
    reader_raster_generation: u64,
    /// Core settings file path.
    settings_path: Option<PathBuf>,
    /// Token used to cancel stale HUD hide timers.
    pub(crate) hud_hide_generation: u64,
    /// Current reader HUD interaction mode.
    pub(crate) hud_interaction: HudInteraction,
    /// Latest GitHub Releases check result.
    pub(crate) update_status: UpdateStatus,
    /// Generation token for in-flight update checks.
    update_generation: u64,
    /// Cover-cache clear confirmation.
    pub(crate) cache_clear_prompt: CacheClearPrompt,
    /// Short Settings status toast.
    pub(crate) settings_toast: Option<String>,
    /// Generation token so a stale toast timer cannot dismiss a newer toast.
    settings_toast_generation: u64,
}

impl PeltaApp {
    fn new(
        prefs: DesktopPrefs,
        settings: AppSettings,
        route: AppRoute,
        prefs_path: Option<PathBuf>,
        settings_path: Option<PathBuf>,
    ) -> Self {
        let mut app = Self {
            prefs,
            settings,
            library: None,
            route,
            prefs_path,
            folder_skipped: false,
            language_dropdown_open: false,
            recording_shortcut: None,
            status: None,
            library_view: LibraryViewState::default(),
            search_focus: None,
            dialog_focus: None,
            library_focus: None,
            settings_focus: None,
            scan_generation: 0,
            last_library_scan: None,
            silent_scan_in_flight: false,
            subscriptions: Vec::new(),
            reader: None,
            reader_focus: None,
            reader_generation: 0,
            reader_raster_generation: 0,
            settings_path,
            hud_hide_generation: 0,
            hud_interaction: HudInteraction::Idle,
            update_status: UpdateStatus::Idle,
            update_generation: 0,
            cache_clear_prompt: CacheClearPrompt::Idle,
            settings_toast: None,
            settings_toast_generation: 0,
        };
        app.open_library_handle();
        app
    }

    fn observe_window_activation(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let sub = cx.observe_window_activation(window, |app, window, cx| {
            let focus = if window.is_window_active() {
                WindowFocus::Active
            } else {
                WindowFocus::Inactive
            };
            app.on_window_activation_changed(focus, cx);
        });
        self.subscriptions.push(sub);
    }

    fn observe_window_bounds(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let sub = cx.observe_window_bounds(window, |app, window, _cx| {
            if let WindowBounds::Windowed(bounds) = window.window_bounds() {
                let saved = SavedWindowBounds {
                    x: px_to_i32(bounds.origin.x),
                    y: px_to_i32(bounds.origin.y),
                    width: px_to_i32(bounds.size.width),
                    height: px_to_i32(bounds.size.height),
                };
                if saved.width >= 400
                    && saved.height >= 300
                    && app.prefs.window_bounds != Some(saved)
                {
                    app.prefs.window_bounds = Some(saved);
                    app.persist_prefs();
                }
            }
        });
        self.subscriptions.push(sub);
    }

    fn on_window_activation_changed(&mut self, focus: WindowFocus, cx: &mut Context<'_, Self>) {
        let now = Instant::now();
        let library = if self.library.is_some() {
            LibraryPresence::Open
        } else {
            LibraryPresence::Unconfigured
        };
        let activity = if self.library_view.is_scanning || self.silent_scan_in_flight {
            ScanActivity::Busy
        } else {
            ScanActivity::Idle
        };
        if should_focus_rescan(
            focus,
            &self.route,
            library,
            activity,
            self.last_library_scan,
            now,
        ) {
            self.start_library_scan(ScanMode::Silent, cx);
        }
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
        if self.reader_focus.is_none() {
            self.reader_focus = Some(cx.focus_handle());
        }
        if self.library_focus.is_none() {
            self.library_focus = Some(cx.focus_handle());
        }
        if self.settings_focus.is_none() {
            self.settings_focus = Some(cx.focus_handle());
        }
    }

    /// Focus handle for the immersive reader.
    pub(crate) fn reader_focus_handle(&self, cx: &mut Context<'_, Self>) -> FocusHandle {
        self.reader_focus
            .clone()
            .unwrap_or_else(|| cx.focus_handle())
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

    /// Focus handle for the library route, used for overflow-menu Escape.
    pub(crate) fn library_focus_handle(&self, cx: &mut Context<'_, Self>) -> FocusHandle {
        self.library_focus
            .clone()
            .unwrap_or_else(|| cx.focus_handle())
    }

    /// Focus handle for the Settings route, used for Escape back to Library.
    pub(crate) fn settings_focus_handle(&self, cx: &mut Context<'_, Self>) -> FocusHandle {
        self.settings_focus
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
        self.library_view.folder_rel_path.clear();
        self.start_library_refresh(cx);
        cx.notify();
    }

    pub(crate) fn show_library(&mut self, cx: &mut Context<'_, Self>) {
        let pending = self.take_progress_write();
        self.reader = None;
        self.route = AppRoute::Library { folder: None };
        self.recording_shortcut = None;
        self.library_view.folder_rel_path.clear();
        if let Some(write) = pending {
            cx.spawn(async move |this, cx| {
                cx.background_spawn(async move { write.commit() }).await;
                this.update(cx, |app, cx| {
                    if matches!(app.route, AppRoute::Library { .. }) {
                        app.reload_listing();
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        } else {
            self.reload_listing();
        }
        cx.notify();
    }

    pub(crate) fn show_folder(&mut self, folder: String, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Library {
            folder: Some(folder.clone()),
        };
        self.library_view.folder_rel_path = folder;
        self.reload_listing();
        cx.notify();
    }

    pub(crate) fn show_settings(&mut self, section: SettingsSection, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Settings(section);
        self.recording_shortcut = None;
        self.library_view.close_card_menu();
        cx.notify();
    }

    pub(crate) fn open_library_comic(
        &mut self,
        comic_id: i64,
        path: PathBuf,
        cx: &mut Context<'_, Self>,
    ) {
        self.route = AppRoute::Reader(ComicSource::Library { comic_id, path });
        cx.notify();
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
        self.start_library_scan(ScanMode::Visible, cx);
    }

    fn start_library_scan(&mut self, mode: ScanMode, cx: &mut Context<'_, Self>) {
        let Some(library) = self.library.clone() else {
            return;
        };
        self.scan_generation = self.scan_generation.saturating_add(1);
        let generation = self.scan_generation;
        self.last_library_scan = Some(Instant::now());
        match mode {
            ScanMode::Visible => {
                self.library_view.is_scanning = true;
                self.library_view.status_banner = None;
                cx.notify();
            }
            ScanMode::Silent => {
                self.silent_scan_in_flight = true;
            }
        }
        cx.spawn(async move |this, cx| {
            let scan_library = Arc::clone(&library);
            let scan = cx
                .background_spawn(async move {
                    let summary = scan_library.scan()?;
                    let folders = collect_sidebar_folders(&scan_library.config().root_dir);
                    Ok::<_, pelta_core::LibraryError>((summary, folders))
                })
                .await;
            this.update(cx, |app, cx| {
                if app.scan_generation != generation {
                    return;
                }
                app.last_library_scan = Some(Instant::now());
                match mode {
                    ScanMode::Visible => app.library_view.is_scanning = false,
                    ScanMode::Silent => app.silent_scan_in_flight = false,
                }
                match scan {
                    Ok((summary, disk_folders)) => {
                        let changed = summary.added > 0
                            || summary.updated > 0
                            || summary.rematched > 0
                            || summary.removed > 0
                            || disk_folders != app.library_view.sidebar_folders;
                        if mode == ScanMode::Visible || changed {
                            app.reload_listing();
                            app.spawn_thumb_jobs(cx);
                            cx.notify();
                        }
                    }
                    Err(err) => {
                        if mode == ScanMode::Visible {
                            app.library_view.status_banner = Some(err.to_string());
                            cx.notify();
                        }
                    }
                }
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
        self.library_view.input_target = match self.library_view.dialog {
            LibraryDialog::RenameFolder(_) => InputTarget::RenameFolder,
            _ => InputTarget::NewFolder,
        };
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Open the Rename Folder dialog for `rel_path`.
    pub(crate) fn open_rename_folder_dialog(
        &mut self,
        rel_path: String,
        current_name: String,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.library_view.open_rename_folder(rel_path, current_name);
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Open the Rename Comic dialog for `rel_path`.
    pub(crate) fn open_rename_comic_dialog(
        &mut self,
        rel_path: String,
        current_title: String,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.library_view.open_rename_comic(rel_path, current_title);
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
        window: &mut Window,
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
            series: None,
            issue_number: None,
            writer: None,
            year: None,
        };
        let folders = move_folder_choices(
            t(self.prefs.language, Key::SidebarLibrary),
            &self.library_view.sidebar_folders,
        );
        self.library_view.open_move(&comic, folders);
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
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
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.library_view.open_trash(rel_path, title);
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.dialog_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Clear the library search query and restore the unfiltered listing.
    pub(crate) fn clear_library_search(&mut self, cx: &mut Context<'_, Self>) {
        self.library_view.search_query.clear();
        self.sync_search_filter();
        cx.notify();
    }

    /// Toggle the overflow menu for one comic cover or list row.
    pub(crate) fn toggle_card_menu(
        &mut self,
        comic_id: i64,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.library_view.toggle_card_menu(comic_id);
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.library_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Toggle the overflow menu for one folder in the grid, list, or sidebar.
    pub(crate) fn toggle_folder_menu(
        &mut self,
        rel_path: String,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.library_view.toggle_folder_menu(rel_path);
        self.ensure_focus_handles(cx);
        if let Some(handle) = &self.library_focus {
            window.focus(handle, cx);
        }
        cx.notify();
    }

    /// Close any open comic or folder overflow menu.
    pub(crate) fn close_card_menu(&mut self, cx: &mut Context<'_, Self>) {
        if self.library_view.open_card_menu.is_some()
            || self.library_view.open_folder_menu.is_some()
        {
            self.library_view.close_card_menu();
            cx.notify();
        }
    }

    /// Mark a library comic as finished on the background executor and refresh.
    pub(crate) fn mark_comic_read(&mut self, comic_id: i64, cx: &mut Context<'_, Self>) {
        self.library_view.close_card_menu();
        let Some(library) = self.library.clone() else {
            cx.notify();
            return;
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.mark_read(comic_id) })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(()) => {
                    app.reload_listing();
                    cx.notify();
                }
                Err(err) => {
                    app.library_view.status_banner = Some(err.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Reset a library comic to unread on the background executor and refresh.
    pub(crate) fn mark_comic_unread(&mut self, comic_id: i64, cx: &mut Context<'_, Self>) {
        self.library_view.close_card_menu();
        let Some(library) = self.library.clone() else {
            cx.notify();
            return;
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.mark_unread(comic_id) })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(()) => {
                    app.reload_listing();
                    cx.notify();
                }
                Err(err) => {
                    app.library_view.status_banner = Some(err.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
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

    /// Rename the folder or comic named in the Rename dialog safely via `pelta-core`.
    pub(crate) fn confirm_rename_folder(&mut self, cx: &mut Context<'_, Self>) {
        let LibraryDialog::RenameFolder(dialog) = self.library_view.dialog.clone() else {
            return;
        };
        let new_name = dialog.new_name.trim().to_owned();
        if new_name.is_empty()
            || new_name.contains('/')
            || new_name.contains('\\')
            || new_name == "."
            || new_name == ".."
        {
            return;
        }
        let Some(library) = self.library.clone() else {
            return;
        };
        let old_rel = dialog.rel_path;
        let target = dialog.target;
        self.library_view.cancel_dialog();
        cx.spawn(async move |this, cx| {
            let old_rel_bg = old_rel.clone();
            let new_name_bg = new_name.clone();
            let result = cx
                .background_spawn(async move {
                    match target {
                        RenameTarget::Folder => library.rename_folder(&old_rel_bg, &new_name_bg),
                        RenameTarget::Comic => library.rename_comic(&old_rel_bg, &new_name_bg),
                    }
                })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(_) => {
                    if target == RenameTarget::Folder {
                        let new_rel = match old_rel.rsplit_once('/') {
                            Some((parent, _)) => format!("{parent}/{new_name}"),
                            None => new_name,
                        };
                        if app.library_view.folder_rel_path == old_rel {
                            app.library_view.folder_rel_path.clone_from(&new_rel);
                            app.route = AppRoute::Library {
                                folder: Some(new_rel),
                            };
                        } else if let Some(rest) = app
                            .library_view
                            .folder_rel_path
                            .strip_prefix(&format!("{old_rel}/"))
                        {
                            let updated = format!("{new_rel}/{rest}");
                            app.library_view.folder_rel_path.clone_from(&updated);
                            app.route = AppRoute::Library {
                                folder: Some(updated),
                            };
                        }
                    }
                    app.reload_listing();
                    app.start_library_refresh(cx);
                }
                Err(err) => {
                    app.library_view.status_banner = Some(err.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Move a comic directly into `dest_rel` (used by sidebar drag-and-drop).
    pub(crate) fn move_comic_to_folder(
        &mut self,
        src_rel: String,
        dest_rel: String,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(library) = self.library.clone() else {
            return;
        };
        let current_parent = src_rel.rsplit_once('/').map_or("", |(parent, _)| parent);
        if current_parent == dest_rel {
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.move_item(&src_rel, &dest_rel) })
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

    /// Send the comic or folder selected in the Trash dialog to the system Trash.
    pub(crate) fn confirm_trash(&mut self, cx: &mut Context<'_, Self>) {
        let LibraryDialog::ConfirmTrash(dialog) = self.library_view.dialog.clone() else {
            return;
        };
        let Some(library) = self.library.clone() else {
            return;
        };
        let rel = dialog.rel_path;
        let rel_bg = rel.clone();
        self.library_view.cancel_dialog();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.remove_item(&rel_bg) })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(()) => {
                    if app.library_view.folder_rel_path == rel
                        || app
                            .library_view
                            .folder_rel_path
                            .starts_with(&format!("{rel}/"))
                    {
                        app.library_view.folder_rel_path.clear();
                        app.route = AppRoute::Library { folder: None };
                    }
                    app.start_library_refresh(cx);
                }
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

    /// Handle global shortcuts (`Quit`, `OpenSettings`) when not recording.
    pub(crate) fn handle_global_shortcut(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        if self.recording_shortcut.is_some() {
            return false;
        }
        if self
            .prefs
            .keybindings
            .matches(ShortcutAction::Quit, &event.keystroke)
        {
            cx.quit();
            return true;
        }
        if self
            .prefs
            .keybindings
            .matches(ShortcutAction::OpenSettings, &event.keystroke)
            && !matches!(self.route, AppRoute::Settings(_))
        {
            self.show_settings(SettingsSection::General, cx);
            return true;
        }
        false
    }

    /// Handle keyboard events at the library root, including SearchLibrary shortcut.
    pub(crate) fn on_library_root_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.handle_global_shortcut(event, cx) {
            return;
        }
        if self.library_view.dialog == LibraryDialog::None
            && self
                .prefs
                .keybindings
                .matches(ShortcutAction::SearchLibrary, &event.keystroke)
        {
            self.focus_search(window, cx);
            return;
        }
        self.on_library_key(event, cx);
    }

    /// Handle control keys for the active library text field.
    pub(crate) fn on_library_key(&mut self, event: &KeyDownEvent, cx: &mut Context<'_, Self>) {
        if self.handle_global_shortcut(event, cx) {
            return;
        }
        match event.keystroke.key.as_str() {
            "backspace" => {
                if let Some(text) = self.library_view.active_text_mut() {
                    text.pop();
                    self.sync_search_filter();
                    cx.notify();
                }
            }
            "escape" => {
                if self.library_view.open_card_menu.is_some()
                    || self.library_view.open_folder_menu.is_some()
                {
                    self.close_card_menu(cx);
                } else if self.library_view.dialog != LibraryDialog::None {
                    self.cancel_library_dialog(cx);
                } else {
                    self.library_view.search_query.clear();
                    self.sync_search_filter();
                    cx.notify();
                }
            }
            "enter" => match self.library_view.dialog {
                LibraryDialog::NewFolder => self.confirm_new_folder(cx),
                LibraryDialog::RenameFolder(_) => self.confirm_rename_folder(cx),
                LibraryDialog::Move(_) => self.confirm_move(cx),
                LibraryDialog::ConfirmTrash(_) => self.confirm_trash(cx),
                LibraryDialog::None => {}
            },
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

    fn persist_settings(&mut self) {
        let Some(path) = &self.settings_path else {
            return;
        };
        if let Err(err) = self.settings.save_to_path(path) {
            self.status = Some(err.to_string());
        }
    }

    fn progress_library(&self) -> Option<Arc<Library>> {
        if let Some(library) = &self.library {
            return Some(Arc::clone(library));
        }
        let root = self
            .prefs
            .library_root
            .clone()
            .unwrap_or_else(default_library_suggestion);
        LibraryConfig::new(root)
            .and_then(Library::open)
            .ok()
            .map(Arc::new)
    }

    fn resume_page(&self, source: &ComicSource) -> usize {
        let Some(library) = self.progress_library() else {
            return 0;
        };
        match source {
            ComicSource::Library { comic_id, .. } => library
                .get_comic(*comic_id)
                .ok()
                .flatten()
                .map_or(0, |comic| usize::try_from(comic.current_page).unwrap_or(0)),
            ComicSource::Standalone(path) => library
                .get_standalone_progress(path)
                .ok()
                .flatten()
                .map_or(0, |progress| {
                    usize::try_from(progress.current_page).unwrap_or(0)
                }),
        }
    }

    fn ensure_reader(
        &mut self,
        source: ComicSource,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let viewport = window.viewport_size();
        let viewport_size = (f32::from(viewport.width), f32::from(viewport.height));
        let scale_factor = window.scale_factor();
        let needs_open = self
            .reader
            .as_ref()
            .is_none_or(|session| session.source != source);
        if needs_open {
            self.start_reader(source, viewport_size, scale_factor, cx);
        } else {
            let mut needs_raster = false;
            if let Some(session) = self.reader.as_mut() {
                let viewport_changed = (session.viewport.0 - viewport_size.0).abs() > 1.0
                    || (session.viewport.1 - viewport_size.1).abs() > 1.0;
                let scale_changed = (session.scale_factor - scale_factor).abs() > 0.01;
                session.viewport = viewport_size;
                session.scale_factor = scale_factor;
                needs_raster =
                    (viewport_changed || scale_changed) && session.status == LoadStatus::Ready;
            }
            if needs_raster {
                self.debounce_reader_raster(cx);
            }
        }
        if let Some(handle) = self.reader_focus.clone() {
            window.focus(&handle, cx);
        }
    }

    fn start_reader(
        &mut self,
        source: ComicSource,
        viewport: (f32, f32),
        scale_factor: f32,
        cx: &mut Context<'_, Self>,
    ) {
        self.reader_generation = self.reader_generation.saturating_add(1);
        let generation = self.reader_generation;
        let resume = self.resume_page(&source);
        let path = match &source {
            ComicSource::Library { path, .. } | ComicSource::Standalone(path) => path.clone(),
        };
        let settings = self.settings.clone();
        let mut session = ReaderSession::loading(source, generation);
        session.viewport = viewport;
        session.scale_factor = scale_factor;
        let raster = reader::RasterParams {
            viewport,
            fit: settings.reading.fit,
            zoom: session.state.zoom,
            scale_factor,
        };
        self.reader = Some(session);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(
                    async move { reader::load_comic(&path, resume, &settings, raster) },
                )
                .await;
            this.update(cx, |app, cx| {
                app.apply_loaded_comic(generation, result, cx);
            })
            .ok();
        })
        .detach();
    }

    fn apply_loaded_comic(
        &mut self,
        generation: u64,
        result: Result<reader::LoadedComic, String>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(session) = self.reader.as_mut() else {
            return;
        };
        if session.generation != generation {
            return;
        }
        match result {
            Ok(loaded) => {
                session.archive = Some(Arc::clone(&loaded.archive));
                session.title = loaded.archive.title().to_owned();
                session.state =
                    reader::ReaderState::new(loaded.archive.page_count(), loaded.anchor);
                session.encoded = loaded.encoded;
                session.page_dims = loaded.dims;
                session.matte_color = loaded.matte;
                session.view_mattes.clear();
                session.view_mattes.insert(loaded.view, loaded.matte);
                session.process_cache.clear();
                session.clear_render_cache();
                let mut display = Vec::with_capacity(loaded.ready.len());
                for item in loaded.ready {
                    let page = item.to_display();
                    display.push(page.clone());
                    session.process_cache.insert(item.key, item.processed);
                    session.insert_render_page(item.key, page);
                }
                session.pages = display;
                session.status = LoadStatus::Ready;
            }
            Err(err) => {
                session.status = LoadStatus::Failed(err);
            }
        }
        cx.notify();
        if self
            .reader
            .as_ref()
            .is_some_and(|session| session.status == LoadStatus::Ready)
        {
            self.persist_reader_progress(cx);
            self.spawn_reader_prefetch(cx);
        }
    }

    fn debounce_reader_raster(&mut self, cx: &mut Context<'_, Self>) {
        self.reader_raster_generation = self.reader_raster_generation.saturating_add(1);
        let generation = self.reader_raster_generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            this.update(cx, |app, cx| {
                if app.reader_raster_generation != generation {
                    return;
                }
                app.reload_reader_view(cx);
            })
            .ok();
        })
        .detach();
    }

    fn reload_reader_view(&mut self, cx: &mut Context<'_, Self>) {
        let settings = self.settings.clone();
        let raster = {
            let Some(session) = self.reader.as_ref() else {
                return;
            };
            reader::RasterParams {
                viewport: session.viewport,
                fit: settings.reading.fit,
                zoom: session.state.zoom,
                scale_factor: session.scale_factor,
            }
        };
        if let Some(session) = self.reader.as_mut() {
            if let Some((pages, matte)) = reader::take_cached_view(session, &settings, raster) {
                session.reload_generation = session.reload_generation.saturating_add(1);
                session.pages = pages;
                session.matte_color = matte;
                session.status = LoadStatus::Ready;
                session.prune_encoded();
                cx.notify();
                self.spawn_reader_prefetch(cx);
                return;
            }
        }
        let Some(session) = self.reader.as_mut() else {
            return;
        };
        let Some(archive) = session.archive.clone() else {
            return;
        };
        let encoded = session.encoded.clone();
        let known_dims = session.page_dims.clone();
        let anchor = session.state.anchor_page;
        let generation = session.generation;
        let process_cache = session.process_cache.clone();
        session.reload_generation = session.reload_generation.saturating_add(1);
        session.prefetch_generation = session.prefetch_generation.saturating_add(1);
        let reload_generation = session.reload_generation;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    reader::reload_view(
                        &archive,
                        &encoded,
                        &known_dims,
                        anchor,
                        &settings,
                        raster,
                        &process_cache,
                    )
                })
                .await;
            this.update(cx, |app, cx| {
                app.apply_reloaded_view(generation, reload_generation, result, cx);
            })
            .ok();
        })
        .detach();
    }

    fn apply_reloaded_view(
        &mut self,
        generation: u64,
        reload_generation: u64,
        result: Result<reader::ReloadedView, String>,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(session) = self.reader.as_mut() else {
            return;
        };
        if session.generation != generation || session.reload_generation != reload_generation {
            return;
        }
        let ready_to_prefetch = match result {
            Ok(reloaded) => {
                session.encoded.extend(reloaded.encoded);
                session.page_dims.extend(reloaded.dims);
                session.matte_color = reloaded.matte;
                session.view_mattes.insert(reloaded.view, reloaded.matte);
                let mut display = Vec::with_capacity(reloaded.ready.len());
                for item in reloaded.ready {
                    let page = item.to_display();
                    display.push(page.clone());
                    session.process_cache.insert(item.key, item.processed);
                    session.insert_render_page(item.key, page);
                }
                session.pages = display;
                session.status = LoadStatus::Ready;
                session.prune_encoded();
                true
            }
            Err(err) => {
                session.status = LoadStatus::Failed(err);
                false
            }
        };
        cx.notify();
        if ready_to_prefetch {
            self.spawn_reader_prefetch(cx);
        }
    }

    fn spawn_reader_prefetch(&mut self, cx: &mut Context<'_, Self>) {
        let settings = self.settings.clone();
        let Some(session) = self.reader.as_mut() else {
            return;
        };
        if session.status != LoadStatus::Ready {
            return;
        }
        let Some(archive) = session.archive.clone() else {
            return;
        };
        session.prefetch_generation = session.prefetch_generation.saturating_add(1);
        let generation = session.generation;
        let prefetch_generation = session.prefetch_generation;
        let anchor = session.state.anchor_page;
        let encoded = session.encoded.clone();
        let known_dims = session.page_dims.clone();
        let existing_cache = session.process_cache.clone();
        let raster = reader::RasterParams {
            viewport: session.viewport,
            fit: settings.reading.fit,
            zoom: session.state.zoom,
            scale_factor: session.scale_factor,
        };
        cx.spawn(async move |this, cx| {
            let batch = cx
                .background_executor()
                .spawn_with_priority(Priority::Low, async move {
                    reader::prefetch_neighbors(
                        &archive,
                        &encoded,
                        &known_dims,
                        anchor,
                        &settings,
                        raster,
                        &existing_cache,
                    )
                })
                .await;
            this.update(cx, |app, _| {
                app.apply_prefetched_pages(generation, prefetch_generation, batch);
            })
            .ok();
        })
        .detach();
    }

    fn apply_prefetched_pages(
        &mut self,
        generation: u64,
        prefetch_generation: u64,
        batch: reader::PrefetchedBatch,
    ) {
        let Some(session) = self.reader.as_mut() else {
            return;
        };
        if session.generation != generation || session.prefetch_generation != prefetch_generation {
            return;
        }
        session.encoded.extend(batch.encoded);
        session.page_dims.extend(batch.dims);
        for (view, matte) in batch.mattes {
            session.view_mattes.insert(view, matte);
        }
        for item in batch.entries {
            let page = item.to_display();
            session.process_cache.insert(item.key, item.processed);
            session.insert_render_page(item.key, page);
        }
        session.prune_encoded();
    }

    fn take_progress_write(&self) -> Option<ProgressWrite> {
        let session = self.reader.as_ref()?;
        if session.state.page_count == 0 {
            return None;
        }
        Some(ProgressWrite {
            library: self.progress_library()?,
            source: session.source.clone(),
            payload: session.state.progress_payload(),
        })
    }

    fn persist_reader_progress(&self, cx: &mut Context<'_, Self>) {
        let Some(write) = self.take_progress_write() else {
            return;
        };
        cx.spawn(async move |_, cx| {
            cx.background_spawn(async move { write.commit() }).await;
        })
        .detach();
    }

    /// Leave the reader, persist progress, and refresh the library listing.
    pub(crate) fn close_reader(&mut self, cx: &mut Context<'_, Self>) {
        self.show_library(cx);
    }

    /// Keyboard handler bound to the reader focus handle.
    pub(crate) fn on_reader_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        reader::handle_key(self, event, window, cx);
    }

    pub(crate) fn on_reader_mouse_move(
        &mut self,
        event: &gpui::MouseMoveEvent,
        viewport: (f32, f32),
        cx: &mut Context<'_, Self>,
    ) {
        let x = f32::from(event.position.x);
        let y = f32::from(event.position.y);
        let mut hud_changed = false;
        let mut dragging = false;
        let mut arm_hide = false;

        if let Some(session) = self.reader.as_mut() {
            if let Some(drag) = session.drag {
                dragging = true;
                let dx = x - drag.last.0;
                let dy = y - drag.last.1;
                session.drag = Some(reader::PanDrag { last: (x, y) });
                let content =
                    session.content_size(self.settings.reading.fit, self.settings.reading.mode);
                session.state.pan_by(dx, dy, viewport, content);
            } else {
                let in_top = y <= reader::HUD_TOP_HOT_ZONE_PX;
                let in_bottom = viewport.1 > 0.0
                    && y >= (viewport.1 - reader::HUD_BOTTOM_HOT_ZONE_PX)
                        .max(reader::HUD_TOP_HOT_ZONE_PX);
                if in_top || in_bottom {
                    self.hud_hide_generation = self.hud_hide_generation.saturating_add(1);
                    if self.hud_interaction == HudInteraction::HoverHideArmed {
                        self.hud_interaction = HudInteraction::Idle;
                    }
                    if session.state.hud == HudVisibility::Hidden {
                        session.state.show_hud();
                        hud_changed = true;
                    }
                } else if self.hud_interaction == HudInteraction::Idle
                    && session.state.hud == HudVisibility::Visible
                {
                    self.hud_interaction = HudInteraction::HoverHideArmed;
                    arm_hide = true;
                }
            }
        }

        if arm_hide {
            reader::schedule_hud_hide(self, cx);
        }
        if hud_changed || dragging {
            cx.notify();
        }
    }

    pub(crate) fn end_reader_drag(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(session) = self.reader.as_mut() {
            session.drag = None;
        }
        cx.notify();
    }

    pub(crate) fn toggle_reader_hud(&mut self, cx: &mut Context<'_, Self>) {
        self.hud_hide_generation = self.hud_hide_generation.saturating_add(1);
        if let Some(session) = self.reader.as_mut() {
            session.state.toggle_hud();
            self.hud_interaction = if session.state.hud == HudVisibility::Visible {
                HudInteraction::Pinned
            } else {
                HudInteraction::Idle
            };
        }
        cx.notify();
    }

    pub(crate) fn reader_step_visual_left(&mut self, cx: &mut Context<'_, Self>) {
        let mode = self.settings.reading.mode;
        let direction = self.settings.reading.direction;
        let next = self
            .reader
            .as_ref()
            .and_then(|session| session.step_visual_left(mode, direction));
        if let Some(page) = next {
            self.reader_go_to(page, cx);
        }
    }

    pub(crate) fn reader_step_visual_right(&mut self, cx: &mut Context<'_, Self>) {
        let mode = self.settings.reading.mode;
        let direction = self.settings.reading.direction;
        let next = self
            .reader
            .as_ref()
            .and_then(|session| session.step_visual_right(mode, direction));
        if let Some(page) = next {
            self.reader_go_to(page, cx);
        }
    }

    pub(crate) fn reader_next(&mut self, cx: &mut Context<'_, Self>) {
        let mode = self.settings.reading.mode;
        let next = self
            .reader
            .as_ref()
            .and_then(|session| session.next_page(mode));
        if let Some(page) = next {
            self.reader_go_to(page, cx);
        }
    }

    pub(crate) fn reader_prev(&mut self, cx: &mut Context<'_, Self>) {
        let mode = self.settings.reading.mode;
        let next = self
            .reader
            .as_ref()
            .and_then(|session| session.prev_page(mode));
        if let Some(page) = next {
            self.reader_go_to(page, cx);
        }
    }

    pub(crate) fn reader_first(&mut self, cx: &mut Context<'_, Self>) {
        let first = self
            .reader
            .as_ref()
            .map_or(0, |_| reader::ReaderState::first_page());
        self.reader_go_to(first, cx);
    }

    pub(crate) fn reader_last(&mut self, cx: &mut Context<'_, Self>) {
        let last = self
            .reader
            .as_ref()
            .map_or(0, |session| session.state.last_page());
        self.reader_go_to(last, cx);
    }

    pub(crate) fn reader_go_to(&mut self, page: usize, cx: &mut Context<'_, Self>) {
        if let Some(session) = self.reader.as_mut() {
            let clamped = reader::clamp_anchor(page, session.state.page_count);
            if clamped == session.state.anchor_page {
                return;
            }
            session.state.go_to(page);
        }
        self.persist_reader_progress(cx);
        self.reader_raster_generation = self.reader_raster_generation.saturating_add(1);
        self.reload_reader_view(cx);
    }

    pub(crate) fn reader_zoom_by(&mut self, delta: f32, cx: &mut Context<'_, Self>) {
        if let Some(session) = self.reader.as_mut() {
            let viewport = session.viewport;
            let content =
                session.content_size(self.settings.reading.fit, self.settings.reading.mode);
            session.state.zoom_by(delta, viewport, content);
        }
        self.debounce_reader_raster(cx);
        cx.notify();
    }

    pub(crate) fn reader_reset_zoom(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(session) = self.reader.as_mut() {
            session.state.reset_zoom();
        }
        self.debounce_reader_raster(cx);
        cx.notify();
    }

    /// Toggle fullscreen and re-rasterize immediately at the new viewport.
    pub(crate) fn toggle_reader_fullscreen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        window.toggle_fullscreen();
        self.reader_raster_generation = self.reader_raster_generation.saturating_add(1);
        self.reload_reader_view(cx);
    }

    pub(crate) fn reader_pan_by(
        &mut self,
        dx: f32,
        dy: f32,
        viewport: (f32, f32),
        cx: &mut Context<'_, Self>,
    ) {
        if let Some(session) = self.reader.as_mut() {
            let content =
                session.content_size(self.settings.reading.fit, self.settings.reading.mode);
            session.state.pan_by(dx, dy, viewport, content);
        }
        cx.notify();
    }

    pub(crate) fn set_reader_mode(
        &mut self,
        mode: pelta_core::ReadingMode,
        cx: &mut Context<'_, Self>,
    ) {
        self.settings.reading.mode = mode;
        self.persist_settings();
        self.reload_reader_view(cx);
    }

    pub(crate) fn set_reader_direction(
        &mut self,
        direction: pelta_core::ReadingDirection,
        cx: &mut Context<'_, Self>,
    ) {
        self.settings.reading.direction = direction;
        self.persist_settings();
        self.reload_reader_view(cx);
    }

    pub(crate) fn set_reader_fit(&mut self, fit: pelta_core::FitMode, cx: &mut Context<'_, Self>) {
        self.settings.reading.fit = fit;
        self.persist_settings();
        self.reader_raster_generation = self.reader_raster_generation.saturating_add(1);
        self.reload_reader_view(cx);
        cx.notify();
    }

    pub(crate) fn set_reader_scaling(
        &mut self,
        scaling: pelta_core::ScalingMode,
        cx: &mut Context<'_, Self>,
    ) {
        self.settings.image.scaling = scaling;
        self.persist_settings();
        self.reload_reader_view(cx);
    }

    pub(crate) fn toggle_reader_auto_levels(&mut self, cx: &mut Context<'_, Self>) {
        self.settings.image.auto_levels = !self.settings.image.auto_levels;
        self.persist_settings();
        self.reload_reader_view(cx);
    }

    pub(crate) fn toggle_reader_auto_contrast(&mut self, cx: &mut Context<'_, Self>) {
        self.settings.image.auto_contrast = !self.settings.image.auto_contrast;
        self.persist_settings();
        self.reload_reader_view(cx);
    }

    pub(crate) fn toggle_reader_auto_matte(&mut self, cx: &mut Context<'_, Self>) {
        self.settings.image.auto_matte = !self.settings.image.auto_matte;
        if let Some(session) = self.reader.as_mut() {
            session.view_mattes.clear();
            if !self.settings.image.auto_matte {
                session.matte_color = None;
            }
        }
        self.persist_settings();
        self.reload_reader_view(cx);
    }

    /// Toggle the sidebar Folders section open or closed and persist the state.
    pub(crate) fn toggle_folders_expanded(&mut self, cx: &mut Context<'_, Self>) {
        self.prefs.folders_expanded = !self.prefs.folders_expanded;
        self.persist_prefs();
        cx.notify();
    }

    /// Begin or cancel recording a new keyboard shortcut for `action`.
    pub(crate) fn toggle_recording_shortcut(
        &mut self,
        action: ShortcutAction,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.recording_shortcut == Some(action) {
            self.recording_shortcut = None;
        } else {
            self.recording_shortcut = Some(action);
            self.ensure_focus_handles(cx);
            if let Some(handle) = &self.settings_focus {
                window.focus(handle, cx);
            }
        }
        cx.notify();
    }

    /// Capture the next keystroke while rebinding a shortcut in Settings → Keyboard.
    pub(crate) fn capture_shortcut(&mut self, event: &KeyDownEvent, cx: &mut Context<'_, Self>) {
        let Some(action) = self.recording_shortcut else {
            return;
        };
        if event.keystroke.key.as_str() == "escape"
            && !event.keystroke.modifiers.control
            && !event.keystroke.modifiers.alt
            && !event.keystroke.modifiers.shift
            && !event.keystroke.modifiers.platform
        {
            self.recording_shortcut = None;
            cx.notify();
            return;
        }
        if let Some(binding) = Keybindings::format_keystroke(&event.keystroke) {
            self.prefs.keybindings.set(action, binding);
            self.recording_shortcut = None;
            self.persist_prefs();
            cx.notify();
        }
    }

    /// Restore all keyboard shortcuts to their default bindings.
    pub(crate) fn reset_keybindings(&mut self, cx: &mut Context<'_, Self>) {
        self.prefs.keybindings = Keybindings::default();
        self.recording_shortcut = None;
        self.persist_prefs();
        cx.notify();
    }

    /// Toggle the interface language dropdown menu.
    pub(crate) fn toggle_language_dropdown(&mut self, cx: &mut Context<'_, Self>) {
        self.language_dropdown_open = !self.language_dropdown_open;
        cx.notify();
    }

    /// Close the interface language dropdown menu if open.
    pub(crate) fn close_language_dropdown(&mut self, cx: &mut Context<'_, Self>) {
        if self.language_dropdown_open {
            self.language_dropdown_open = false;
            cx.notify();
        }
    }

    /// Switch UI language and persist desktop prefs.
    pub(crate) fn set_language(&mut self, language: Language, cx: &mut Context<'_, Self>) {
        self.prefs.language = language;
        self.language_dropdown_open = false;
        self.persist_prefs();
        cx.notify();
    }

    /// Switch Light / Dark / System and persist desktop prefs.
    pub(crate) fn set_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<'_, Self>) {
        self.prefs.theme_mode = mode;
        self.persist_prefs();
        cx.notify();
    }

    /// Switch the named accent swatch and persist desktop prefs.
    pub(crate) fn set_named_accent(&mut self, accent: NamedAccent, cx: &mut Context<'_, Self>) {
        self.prefs.accent = crate::prefs::AccentColor::Named(accent);
        self.persist_prefs();
        cx.notify();
    }

    /// Return to first-run onboarding.
    pub(crate) fn rerun_onboarding(&mut self, cx: &mut Context<'_, Self>) {
        self.prefs.onboarding_completed = false;
        self.persist_prefs();
        self.route = AppRoute::Onboarding;
        cx.notify();
    }

    /// Ask before clearing the cover cache.
    pub(crate) fn prompt_clear_cover_cache(&mut self, cx: &mut Context<'_, Self>) {
        if self.library.is_none() {
            self.show_settings_toast(
                t(self.prefs.language, Key::SettingsNoLibrary).to_owned(),
                cx,
            );
            return;
        }
        self.cache_clear_prompt = CacheClearPrompt::Confirming;
        cx.notify();
    }

    /// Dismiss the cover-cache confirmation.
    pub(crate) fn cancel_clear_cover_cache(&mut self, cx: &mut Context<'_, Self>) {
        self.cache_clear_prompt = CacheClearPrompt::Idle;
        cx.notify();
    }

    /// Clear cached cover thumbnails on a background thread.
    pub(crate) fn confirm_clear_cover_cache(&mut self, cx: &mut Context<'_, Self>) {
        self.cache_clear_prompt = CacheClearPrompt::Idle;
        let Some(library) = self.library.clone() else {
            self.show_settings_toast(
                t(self.prefs.language, Key::SettingsNoLibrary).to_owned(),
                cx,
            );
            return;
        };
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { library.clear_thumb_cache() })
                .await;
            this.update(cx, |app, cx| match result {
                Ok(()) => {
                    app.library_view.thumb_paths.clear();
                    app.show_settings_toast(
                        t(app.prefs.language, Key::SettingsClearCacheDone).to_owned(),
                        cx,
                    );
                }
                Err(err) => {
                    app.show_settings_toast(
                        format!(
                            "{} {err}",
                            t(app.prefs.language, Key::SettingsClearCacheFailed)
                        ),
                        cx,
                    );
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Show a Settings toast and auto-dismiss it after 3.5 seconds.
    pub(crate) fn show_settings_toast(&mut self, message: String, cx: &mut Context<'_, Self>) {
        self.settings_toast_generation = self.settings_toast_generation.saturating_add(1);
        let generation = self.settings_toast_generation;
        self.settings_toast = Some(message);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3500))
                .await;
            this.update(cx, |app, cx| {
                if app.settings_toast_generation == generation {
                    app.settings_toast = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Dismiss the Settings toast immediately.
    pub(crate) fn dismiss_settings_toast(&mut self, cx: &mut Context<'_, Self>) {
        self.settings_toast_generation = self.settings_toast_generation.saturating_add(1);
        self.settings_toast = None;
        cx.notify();
    }

    /// Run a manual GitHub Releases check on the background executor.
    pub(crate) fn check_for_updates(&mut self, cx: &mut Context<'_, Self>) {
        self.start_update_check(cx);
    }

    fn start_update_check(&mut self, cx: &mut Context<'_, Self>) {
        if self.update_status == UpdateStatus::Checking {
            return;
        }
        self.update_generation = self.update_generation.saturating_add(1);
        let generation = self.update_generation;
        self.update_status = UpdateStatus::Checking;
        cx.notify();
        let version = env!("CARGO_PKG_VERSION").to_owned();
        cx.spawn(async move |this, cx| {
            let status = cx
                .background_spawn(async move { updates::check_github_releases(&version) })
                .await;
            this.update(cx, |app, cx| {
                if app.update_generation != generation {
                    return;
                }
                app.update_status = status;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

struct ProgressWrite {
    library: Arc<Library>,
    source: ComicSource,
    payload: reader::ProgressPayload,
}

impl ProgressWrite {
    fn commit(self) {
        match self.source {
            ComicSource::Library { comic_id, .. } => {
                let _ = self.library.update_progress(
                    comic_id,
                    self.payload.current_page,
                    self.payload.page_count,
                );
            }
            ComicSource::Standalone(path) => {
                let _ = self.library.update_standalone_progress(
                    &path,
                    self.payload.current_page,
                    self.payload.page_count,
                );
            }
        }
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.ensure_focus_handles(cx);
        if self.library.is_some() && !self.library_view.listed && !self.library_view.is_scanning {
            self.start_library_refresh(cx);
        }
        let palette = self.palette(cx);
        let route = self.route.clone();
        let show_sidebar = sidebar_visible(&route);
        if let AppRoute::Reader(source) = &route {
            self.ensure_reader(source.clone(), window, cx);
        }
        if matches!(route, AppRoute::Settings(_)) {
            if let Some(handle) = self.settings_focus.clone() {
                window.focus(&handle, cx);
            }
        }

        div()
            .id("pelta-root")
            .size_full()
            .flex()
            .font_family("Inter")
            .bg(rgb(palette.bg))
            .text_color(rgb(palette.text))
            .when(show_sidebar, |el| {
                el.child(sidebar::render(self, palette, cx))
            })
            .child(div().flex_1().h_full().min_w_0().child(match route {
                AppRoute::Onboarding => onboarding::render(self, palette, cx).into_any_element(),
                AppRoute::Library { .. } => {
                    library::render(self, palette, window, cx).into_any_element()
                }
                AppRoute::Reader(_) => reader::render(self, palette, window, cx).into_any_element(),
                AppRoute::Settings(section) => {
                    settings::render(self, palette, section, cx).into_any_element()
                }
            }))
    }
}

/// Desktop application identifier matching `com.pelta.ComicReader.desktop`.
const APP_ID: &str = "com.pelta.ComicReader";

/// Bundled PNG application icon used for X11 `_NET_WM_ICON`.
const APP_ICON_PNG: &[u8] = include_bytes!("../../../packaging/linux/com.pelta.ComicReader.png");

fn window_icon() -> Option<Arc<image::RgbaImage>> {
    image::load_from_memory(APP_ICON_PNG)
        .ok()
        .map(|decoded| Arc::new(decoded.to_rgba8()))
}

fn px_to_i32(value: Pixels) -> i32 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "window pixel coordinates fit comfortably in i32"
    )]
    {
        f32::from(value).round() as i32
    }
}

fn i32_to_px(value: i32) -> Pixels {
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "window pixel coordinates are small integers"
    )]
    {
        px(value as f32)
    }
}

/// Open the main window and run the GPUI event loop.
pub(crate) fn run(prefs: DesktopPrefs, settings: AppSettings, cli: &CliArgs) {
    let route = crate::nav::initial_route(&prefs, cli);
    let prefs_path = DesktopPrefs::default_prefs_path();
    let settings_path = AppSettings::default_config_path();
    application()
        .with_assets(gpui_kit::assets::AllAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            cx.on_action(|_: &AppQuit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new("cmd-q", AppQuit, None)]);
            cx.set_menus(vec![Menu {
                name: SharedString::from("Pelta CBR"),
                items: vec![
                    MenuItem::os_submenu("Services", SystemMenuType::Services),
                    MenuItem::separator(),
                    MenuItem::action("Quit Pelta CBR", AppQuit),
                ],
                disabled: false,
            }]);
            let bounds = if let Some(saved) = prefs.window_bounds {
                Bounds::new(
                    Point::new(i32_to_px(saved.x), i32_to_px(saved.y)),
                    size(
                        i32_to_px(saved.width.max(640)),
                        i32_to_px(saved.height.max(480)),
                    ),
                )
            } else {
                Bounds::centered(None, size(px(1100.0), px(720.0)), cx)
            };
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some(SharedString::from("Pelta CBR")),
                        ..Default::default()
                    }),
                    app_id: Some(APP_ID.to_owned()),
                    icon: window_icon(),
                    ..Default::default()
                },
                move |window, cx| {
                    cx.new(|cx| {
                        let mut app = PeltaApp::new(
                            prefs.clone(),
                            settings.clone(),
                            route.clone(),
                            prefs_path.clone(),
                            settings_path.clone(),
                        );
                        app.observe_window_activation(window, cx);
                        app.observe_window_bounds(window, cx);
                        app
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
            None,
        );
        assert_eq!(
            app.settings.reading.direction,
            ReadingDirection::LeftToRight
        );
        assert_eq!(app.update_status, crate::updates::UpdateStatus::Idle);
    }

    #[test]
    fn settings_round_trip_reading_image_and_desktop_prefs() {
        let dir = std::env::temp_dir().join(format!(
            "pelta-desktop-settings-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let settings_path = dir.join("settings.json");
        let prefs_path = dir.join("desktop_prefs.json");

        let mut settings = AppSettings::default();
        settings.reading.mode = pelta_core::ReadingMode::TwoPageSpreads;
        settings.reading.direction = ReadingDirection::RightToLeft;
        settings.reading.fit = pelta_core::FitMode::FitWidth;
        settings.image.scaling = pelta_core::ScalingMode::Lanczos3;
        settings.image.auto_levels = true;
        settings.image.auto_contrast = true;
        settings.image.auto_matte = false;
        settings
            .save_to_path(&settings_path)
            .expect("save settings");
        let loaded_settings = AppSettings::load_from_path(&settings_path).expect("load settings");
        assert_eq!(
            loaded_settings.reading.mode,
            pelta_core::ReadingMode::TwoPageSpreads
        );
        assert_eq!(
            loaded_settings.reading.direction,
            ReadingDirection::RightToLeft
        );
        assert_eq!(loaded_settings.reading.fit, pelta_core::FitMode::FitWidth);
        assert_eq!(
            loaded_settings.image.scaling,
            pelta_core::ScalingMode::Lanczos3
        );
        assert!(loaded_settings.image.auto_levels);
        assert!(loaded_settings.image.auto_contrast);
        assert!(!loaded_settings.image.auto_matte);

        let prefs = crate::prefs::DesktopPrefs {
            theme_mode: crate::prefs::ThemeMode::Dark,
            accent: crate::prefs::AccentColor::Named(crate::prefs::NamedAccent::Emerald),
            density: crate::prefs::Density::Comfortable,
            library_layout: crate::prefs::LibraryLayout::List,
            language: crate::prefs::Language::Es,
            onboarding_completed: true,
            ..crate::prefs::DesktopPrefs::default()
        };
        prefs.save_to_path(&prefs_path).expect("save prefs");
        let loaded_prefs =
            crate::prefs::DesktopPrefs::load_from_path(&prefs_path).expect("load prefs");
        assert_eq!(loaded_prefs, prefs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn utf16_round_trip_for_accented_text() {
        let text = "ação";
        assert_eq!(utf16_to_byte(text, 0), 0);
        let bytes = utf16_to_byte(text, 4);
        assert_eq!(bytes, text.len());
        assert_eq!(byte_to_utf16(text, text.len()), 4);
    }

    #[test]
    fn lucide_search_icon_asset_loads() {
        use gpui::AssetSource;
        let path = gpui_kit::assets::IconName::Search.path();
        assert_eq!(path.as_ref(), "icons/search.svg");
        let loaded = gpui_kit::assets::AllAssets
            .load(path.as_ref())
            .expect("asset lookup");
        let bytes = loaded.expect("search icon bytes");
        assert!(
            bytes.starts_with(b"<svg") || bytes.windows(4).any(|window| window == b"<svg"),
            "search icon should be an SVG"
        );
    }

    #[test]
    fn lucide_overflow_and_nav_icons_load_from_all_assets() {
        use gpui::AssetSource;
        for icon in [
            gpui_kit::assets::IconName::Trash,
            gpui_kit::assets::IconName::Image,
            gpui_kit::assets::IconName::LayoutGrid,
            gpui_kit::assets::IconName::List,
            gpui_kit::assets::IconName::Library,
            gpui_kit::assets::IconName::X,
            gpui_kit::assets::IconName::Ellipsis,
            gpui_kit::assets::IconName::CircleCheck,
            gpui_kit::assets::IconName::RotateCcw,
        ] {
            let path = icon.path();
            let loaded = gpui_kit::assets::AllAssets
                .load(path.as_ref())
                .expect("asset lookup");
            let bytes = loaded.expect("icon bytes");
            assert!(
                bytes.starts_with(b"<svg") || bytes.windows(4).any(|window| window == b"<svg"),
                "{path} should be an SVG"
            );
        }
    }

    #[test]
    fn focus_rescan_debounces_and_requires_library_route() {
        let now = Instant::now();
        let lib_route = AppRoute::Library { folder: None };
        let reader_route = AppRoute::Reader(ComicSource::Standalone(PathBuf::from("/tmp/a.cbz")));

        assert!(should_focus_rescan(
            WindowFocus::Active,
            &lib_route,
            LibraryPresence::Open,
            ScanActivity::Idle,
            None,
            now
        ));
        assert!(!should_focus_rescan(
            WindowFocus::Inactive,
            &lib_route,
            LibraryPresence::Open,
            ScanActivity::Idle,
            None,
            now
        ));
        assert!(!should_focus_rescan(
            WindowFocus::Active,
            &reader_route,
            LibraryPresence::Open,
            ScanActivity::Idle,
            None,
            now
        ));
        assert!(!should_focus_rescan(
            WindowFocus::Active,
            &lib_route,
            LibraryPresence::Unconfigured,
            ScanActivity::Idle,
            None,
            now
        ));
        assert!(!should_focus_rescan(
            WindowFocus::Active,
            &lib_route,
            LibraryPresence::Open,
            ScanActivity::Busy,
            None,
            now
        ));
        // Within 2s debounce window -> skip.
        assert!(!should_focus_rescan(
            WindowFocus::Active,
            &lib_route,
            LibraryPresence::Open,
            ScanActivity::Idle,
            Some(now),
            now + Duration::from_secs(1)
        ));
        // After 2s debounce window -> allow.
        assert!(should_focus_rescan(
            WindowFocus::Active,
            &lib_route,
            LibraryPresence::Open,
            ScanActivity::Idle,
            Some(now),
            now + FOCUS_RESCAN_DEBOUNCE
        ));
    }
}
