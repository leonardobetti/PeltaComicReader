//! Compact 220px sidebar for library and settings routes.

use gpui::{
    div, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled,
};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::nav::{AppRoute, SettingsSection};
use crate::theme::ThemePalette;

/// Sidebar width in pixels.
pub(crate) const SIDEBAR_WIDTH: f32 = 220.0;

/// Whether a sidebar row is the current destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavState {
    /// Current route.
    Active,
    /// Not the current route.
    Idle,
}

/// Render the compact sidebar.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let library_state = if matches!(app.route, AppRoute::Library { .. }) && !app.show_continue {
        NavState::Active
    } else {
        NavState::Idle
    };
    let continue_state = if app.show_continue {
        NavState::Active
    } else {
        NavState::Idle
    };
    let settings_state = if matches!(app.route, AppRoute::Settings(_)) {
        NavState::Active
    } else {
        NavState::Idle
    };
    let continue_count = app.library_view.continue_reading.len();
    let continue_label = if continue_count == 0 {
        t(lang, Key::SidebarContinueReading).to_owned()
    } else {
        format!(
            "{} ({continue_count})",
            t(lang, Key::SidebarContinueReading)
        )
    };

    let mut folders = div()
        .id("sidebar-folders")
        .flex_1()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.0));
    if app.library_view.sidebar_folders.is_empty() {
        folders = folders.child(
            div()
                .px(px(8.0))
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SidebarFoldersEmpty)),
        );
    } else {
        for folder in &app.library_view.sidebar_folders {
            let rel = folder.rel_path.clone();
            let active = matches!(&app.route, AppRoute::Library { folder: Some(current) } if current == &folder.rel_path)
                && !app.show_continue;
            folders = folders.child(
                div()
                    .id(SharedString::from(format!(
                        "sidebar-folder-{}",
                        folder.rel_path
                    )))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .bg(rgb(if active {
                        palette.surface
                    } else {
                        palette.sidebar_bg
                    }))
                    .text_sm()
                    .text_color(rgb(palette.text))
                    .cursor_pointer()
                    .truncate()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show_folder(rel.clone(), cx);
                    }))
                    .child(folder.rel_path.clone()),
            );
        }
    }

    div()
        .id("sidebar")
        .w(px(SIDEBAR_WIDTH))
        .h_full()
        .flex()
        .flex_col()
        .bg(rgb(palette.sidebar_bg))
        .border_r_1()
        .border_color(rgb(palette.border))
        .px(px(12.0))
        .py(px(16.0))
        .child(
            div()
                .px(px(8.0))
                .pb(px(16.0))
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette.text))
                .child(t(lang, Key::AppName)),
        )
        .child(nav_item(
            "nav-library",
            t(lang, Key::SidebarLibrary).to_owned(),
            library_state,
            palette,
            cx.listener(|this, _, _, cx| this.show_library(cx)),
        ))
        .child(nav_item(
            "nav-continue",
            continue_label,
            continue_state,
            palette,
            cx.listener(|this, _, _, cx| this.show_continue_reading(cx)),
        ))
        .child(
            div()
                .pt(px(20.0))
                .px(px(8.0))
                .pb(px(8.0))
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SidebarFolders)),
        )
        .child(folders)
        .child(nav_item(
            "nav-add",
            t(lang, Key::SidebarAddComic).to_owned(),
            NavState::Idle,
            palette,
            cx.listener(|this, _, _, cx| this.add_comics(cx)),
        ))
        .child(nav_item(
            "nav-open",
            t(lang, Key::SidebarOpenFile).to_owned(),
            NavState::Idle,
            palette,
            cx.listener(|this, _, _, cx| this.open_file(cx)),
        ))
        .child(settings_nav_item(app, settings_state, palette, cx))
}

fn settings_nav_item(
    app: &PeltaApp,
    state: NavState,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let update_ready = matches!(
        app.update_status,
        crate::updates::UpdateStatus::Available { .. }
    );
    let bg = match state {
        NavState::Active => palette.surface,
        NavState::Idle => palette.sidebar_bg,
    };
    let mut row = div()
        .id("nav-settings")
        .px(px(8.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(palette.text))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_between()
        .on_click(cx.listener(|this, _, _, cx| this.show_settings(SettingsSection::General, cx)))
        .child(t(lang, Key::SidebarSettings).to_owned());
    if update_ready {
        row = row.child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded(px(999.0))
                .bg(rgb(palette.accent)),
        );
    }
    row
}

fn nav_item(
    id: &'static str,
    label: String,
    state: NavState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let bg = match state {
        NavState::Active => palette.surface,
        NavState::Idle => palette.sidebar_bg,
    };
    div()
        .id(id)
        .px(px(8.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(palette.text))
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}
