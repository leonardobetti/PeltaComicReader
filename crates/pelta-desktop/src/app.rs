//! Root GPUI view and frozen navigation / settings bus.

use std::fs;
use std::path::PathBuf;

use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, FontWeight, InteractiveElement,
    IntoElement, ParentElement, PathPromptOptions, QuitMode, Render, SharedString,
    StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions,
};
use gpui_platform::application;
use pelta_core::{AppSettings, Library, LibraryConfig, LibraryFilter, LibraryNode, LibrarySort};

use crate::i18n::{t, Key};
use crate::nav::{sidebar_visible, AppRoute, CliArgs, ComicSource, SettingsSection};
use crate::prefs::{default_library_suggestion, DesktopPrefs, LibraryLayout};
use crate::theme::{palette_for, ThemePalette};
use crate::views::{onboarding, sidebar};

/// Root application state owned by the GPUI window.
pub(crate) struct PeltaApp {
    /// Desktop prefs snapshot.
    pub(crate) prefs: DesktopPrefs,
    /// Core reading / image settings snapshot.
    pub(crate) settings: AppSettings,
    /// Open library handle, if a root folder is configured.
    pub(crate) library: Option<Library>,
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
        };
        app.reopen_library();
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

    fn reopen_library(&mut self) {
        let Some(root) = self.prefs.library_root.clone() else {
            self.library = None;
            return;
        };
        match LibraryConfig::new(&root).and_then(Library::open) {
            Ok(library) => {
                if let Err(err) = library.scan() {
                    self.status = Some(err.to_string());
                }
                self.library = Some(library);
            }
            Err(err) => {
                self.library = None;
                self.status = Some(err.to_string());
            }
        }
    }

    pub(crate) fn choose_library_folder(&mut self, cx: &mut Context<'_, Self>) {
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
        self.reopen_library();
        self.route = AppRoute::Library { folder: None };
        self.show_continue = false;
        cx.notify();
    }

    pub(crate) fn show_library(&mut self, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Library { folder: None };
        self.show_continue = false;
        cx.notify();
    }

    pub(crate) fn show_folder(&mut self, folder: String, cx: &mut Context<'_, Self>) {
        self.route = AppRoute::Library {
            folder: Some(folder),
        };
        self.show_continue = false;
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

    fn palette(&self, cx: &App) -> ThemePalette {
        palette_for(&self.prefs, cx.window_appearance())
    }
}

impl Render for PeltaApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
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
                AppRoute::Library { .. } => {
                    library_panel(self, palette, lang, cx).into_any_element()
                }
                AppRoute::Reader(source) => {
                    reader_panel(self, palette, lang, &source, cx).into_any_element()
                }
                AppRoute::Settings(section) => {
                    settings_panel(self, palette, lang, section, cx).into_any_element()
                }
            }))
    }
}

fn library_panel(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let title = if app.show_continue {
        t(lang, Key::SidebarContinueReading)
    } else {
        t(lang, Key::LibraryTitle)
    };
    let body = if app.show_continue {
        t(lang, Key::LibraryContinuePlaceholder)
    } else {
        t(lang, Key::LibraryPlaceholder)
    };
    let layout = match app.prefs.library_layout {
        LibraryLayout::Grid => t(lang, Key::OnboardingLayoutGrid),
        LibraryLayout::List => t(lang, Key::OnboardingLayoutList),
    };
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
                .child(title),
        )
        .child(div().text_color(rgb(palette.accent)).child(layout))
        .child(div().text_color(rgb(palette.text_muted)).child(body));

    if app.show_continue {
        if let Some(library) = &app.library {
            if let Ok(comics) = library.continue_reading(12) {
                for comic in comics {
                    root = root.child(comic_row(library, comic, palette, cx));
                }
            }
        }
    } else if let Some(library) = &app.library {
        let folder = match &app.route {
            AppRoute::Library { folder } => folder.as_deref().unwrap_or(""),
            _ => "",
        };
        if let Ok(nodes) =
            library.list_nodes_in_folder(folder, &LibraryFilter::default(), LibrarySort::Recent)
        {
            for node in nodes {
                match node {
                    LibraryNode::Folder(folder) => {
                        let rel = folder.rel_path.clone();
                        root = root.child(
                            div()
                                .id(SharedString::from(format!("folder-{}", folder.rel_path)))
                                .cursor_pointer()
                                .text_color(rgb(palette.accent))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_folder(rel.clone(), cx);
                                }))
                                .child(folder.name),
                        );
                    }
                    LibraryNode::Comic(comic) => {
                        root = root.child(comic_row(library, comic, palette, cx));
                    }
                }
            }
        }
    }

    root.when_some(app.status.clone(), |el, status| {
        el.child(div().text_color(rgb(palette.danger)).child(status))
    })
}

fn comic_row(
    library: &Library,
    comic: pelta_core::ComicRecord,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let path = library.config().root_dir.join(&comic.rel_path);
    let comic_id = comic.id;
    div()
        .id(SharedString::from(format!("comic-{comic_id}")))
        .cursor_pointer()
        .text_color(rgb(palette.text))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_library_comic(comic_id, path.clone(), cx);
        }))
        .child(comic.title)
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
}
