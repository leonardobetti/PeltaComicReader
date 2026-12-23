//! Compact 220px sidebar for library and settings routes.

use gpui::{
    div, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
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
            t(lang, Key::SidebarLibrary),
            library_state,
            palette,
            cx.listener(|this, _, _, cx| this.show_library(cx)),
        ))
        .child(nav_item(
            "nav-continue",
            t(lang, Key::SidebarContinueReading),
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
        .child(
            div()
                .px(px(8.0))
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SidebarFoldersEmpty)),
        )
        .child(div().flex_1())
        .child(nav_item(
            "nav-add",
            t(lang, Key::SidebarAddComic),
            NavState::Idle,
            palette,
            cx.listener(|this, _, _, cx| this.show_library(cx)),
        ))
        .child(nav_item(
            "nav-open",
            t(lang, Key::SidebarOpenFile),
            NavState::Idle,
            palette,
            cx.listener(|this, _, _, cx| this.open_file(cx)),
        ))
        .child(nav_item(
            "nav-settings",
            t(lang, Key::SidebarSettings),
            settings_state,
            palette,
            cx.listener(|this, _, _, cx| this.show_settings(SettingsSection::General, cx)),
        ))
}

fn nav_item(
    id: &'static str,
    label: &'static str,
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
