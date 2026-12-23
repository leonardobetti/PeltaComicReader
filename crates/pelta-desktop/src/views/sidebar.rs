//! Compact 220px sidebar for the library route.

use gpui::{
    div, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::{icon, tabular_nums};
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
    let continue_count = app.library_view.continue_reading.len();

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
                    .min_h(px(38.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(8.0))
                    .bg(rgb(if active {
                        palette.surface
                    } else {
                        palette.sidebar_bg
                    }))
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.text))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(palette.surface_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show_folder(rel.clone(), cx);
                    }))
                    .child(icon(IconName::Folder, 16.0, palette.text_muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(folder.rel_path.clone()),
                    ),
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
            IconName::Library,
            t(lang, Key::SidebarLibrary).to_owned(),
            library_state,
            None,
            palette,
            cx.listener(|this, _, _, cx| this.show_library(cx)),
        ))
        .child(nav_item(
            "nav-continue",
            IconName::BookOpen,
            t(lang, Key::SidebarContinueReading).to_owned(),
            continue_state,
            Some(continue_count),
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
            IconName::Plus,
            t(lang, Key::SidebarAddComic).to_owned(),
            NavState::Idle,
            None,
            palette,
            cx.listener(|this, _, _, cx| this.add_comics(cx)),
        ))
        .child(nav_item(
            "nav-open",
            IconName::File,
            t(lang, Key::SidebarOpenFile).to_owned(),
            NavState::Idle,
            None,
            palette,
            cx.listener(|this, _, _, cx| this.open_file(cx)),
        ))
        .child(settings_nav_item(app, palette, cx))
}

fn settings_nav_item(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let update_ready = matches!(
        app.update_status,
        crate::updates::UpdateStatus::Available { .. }
    );
    let mut row = div()
        .id("nav-settings")
        .min_h(px(40.0))
        .px(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(palette.sidebar_bg))
        .text_color(rgb(palette.text))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(cx.listener(|this, _, _, cx| this.show_settings(SettingsSection::General, cx)))
        .child(icon(IconName::Settings, 16.0, palette.text))
        .child(
            div()
                .flex_1()
                .child(t(lang, Key::SidebarSettings).to_owned()),
        );
    if update_ready {
        row = row.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .rounded(px(999.0))
                .bg(rgb(palette.accent)),
        );
    }
    row
}

fn nav_item(
    id: &'static str,
    glyph: IconName,
    label: String,
    state: NavState,
    count: Option<usize>,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let bg = match state {
        NavState::Active => palette.surface,
        NavState::Idle => palette.sidebar_bg,
    };
    let mut row = div()
        .id(id)
        .min_h(px(40.0))
        .px(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(palette.text))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(glyph, 16.0, palette.text))
        .child(div().flex_1().min_w_0().truncate().child(label));
    if let Some(count) = count {
        if count > 0 {
            row = row.child(
                div()
                    .px(px(6.0))
                    .py(px(1.0))
                    .rounded(px(999.0))
                    .bg(rgb(palette.surface_elevated))
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .font_features(tabular_nums())
                    .child(count.to_string()),
            );
        }
    }
    row
}
