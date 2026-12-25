//! Compact 220px sidebar for the library route.

use gpui::{
    div, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::nav::{AppRoute, SettingsSection};
use crate::theme::ThemePalette;
use crate::views::library::{folder_overflow_menu, DraggedComic};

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
    let library_state = if matches!(app.route, AppRoute::Library { .. }) {
        NavState::Active
    } else {
        NavState::Idle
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
            let drop_rel = folder.rel_path.clone();
            let menu_rel = folder.rel_path.clone();
            let folder_name = folder.name.clone();
            let active = matches!(&app.route, AppRoute::Library { folder: Some(current) } if current == &folder.rel_path);
            let menu_open =
                app.library_view.open_folder_menu.as_deref() == Some(folder.rel_path.as_str());
            folders = folders.child(
                div()
                    .id(SharedString::from(format!(
                        "sidebar-folder-{}",
                        folder.rel_path
                    )))
                    .relative()
                    .min_h(px(34.0))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(if active {
                        palette.sidebar_active
                    } else {
                        palette.sidebar_bg
                    }))
                    .text_size(px(13.0))
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(palette.text))
                    .cursor_pointer()
                    .hover(move |style| {
                        if active {
                            style
                        } else {
                            style.bg(palette.sidebar_hover())
                        }
                    })
                    .drag_over::<DraggedComic>(move |style, _, _, _| {
                        style
                            .bg(rgb(palette.accent))
                            .text_color(rgb(palette.accent_fg))
                    })
                    .on_drop(cx.listener(move |this, dragged: &DraggedComic, _, cx| {
                        this.move_comic_to_folder(dragged.rel_path.clone(), drop_rel.clone(), cx);
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.close_card_menu(cx);
                        this.show_folder(rel.clone(), cx);
                    }))
                    .child(icon(IconName::Folder, 14.0, palette.text))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(folder.rel_path.clone()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "sidebar-folder-menu-{}",
                                folder.rel_path
                            )))
                            .w(px(22.0))
                            .h(px(22.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.0))
                            .hover(move |style| style.bg(palette.sidebar_hover()))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.toggle_folder_menu(menu_rel.clone(), window, cx);
                            }))
                            .child(icon(IconName::Ellipsis, 13.0, palette.text_muted)),
                    )
                    .when(menu_open, |el| {
                        el.child(folder_overflow_menu(
                            folder.rel_path.clone(),
                            folder_name.clone(),
                            palette,
                            lang,
                            cx,
                        ))
                    }),
            );
        }
    }

    div()
        .id("sidebar")
        .w(px(SIDEBAR_WIDTH))
        .h_full()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .bg(rgb(palette.sidebar_bg))
        .border_r_1()
        .border_color(rgb(palette.border))
        .px(px(12.0))
        .py(px(16.0))
        .child(
            div()
                .min_h(px(34.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .text_lg()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(palette.text))
                .child(t(lang, Key::AppName)),
        )
        .child(
            div()
                .h(px(1.0))
                .w_full()
                .bg(rgb(palette.border_subtle))
                .my(px(8.0)),
        )
        .child(
            nav_item(
                "nav-library",
                IconName::Library,
                t(lang, Key::SidebarLibrary).to_owned(),
                library_state,
                palette,
                cx.listener(|this, _, _, cx| this.show_library(cx)),
            )
            .drag_over::<DraggedComic>(move |style, _, _, _| {
                style
                    .bg(rgb(palette.accent))
                    .text_color(rgb(palette.accent_fg))
            })
            .on_drop(cx.listener(|this, dragged: &DraggedComic, _, cx| {
                this.move_comic_to_folder(dragged.rel_path.clone(), String::new(), cx);
            })),
        )
        .child(settings_nav_item(app, palette, cx))
        .child(
            div()
                .id("sidebar-folders-toggle")
                .mt(px(16.0))
                .mb(px(2.0))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .cursor_pointer()
                .hover(move |style| style.bg(palette.sidebar_hover()))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_folders_expanded(cx)))
                .child(t(lang, Key::SidebarFolders))
                .child(icon(
                    if app.prefs.folders_expanded {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    },
                    13.0,
                    palette.text_muted,
                )),
        )
        .child(if app.prefs.folders_expanded {
            folders.into_any_element()
        } else {
            div().flex_1().into_any_element()
        })
        .child(nav_item(
            "nav-add",
            IconName::Plus,
            t(lang, Key::SidebarAddComic).to_owned(),
            NavState::Idle,
            palette,
            cx.listener(|this, _, _, cx| this.add_comics(cx)),
        ))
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
        .min_h(px(34.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .bg(rgb(palette.sidebar_bg))
        .text_size(px(13.0))
        .text_color(rgb(palette.text))
        .font_weight(FontWeight::NORMAL)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .hover(move |style| style.bg(palette.sidebar_hover()))
        .on_click(cx.listener(|this, _, _, cx| this.show_settings(SettingsSection::General, cx)))
        .child(icon(IconName::Settings, 14.0, palette.text))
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
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let (bg, weight) = match state {
        NavState::Active => (palette.sidebar_active, FontWeight::MEDIUM),
        NavState::Idle => (palette.sidebar_bg, FontWeight::NORMAL),
    };
    div()
        .id(id)
        .min_h(px(34.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .bg(rgb(bg))
        .text_size(px(13.0))
        .text_color(rgb(palette.text))
        .font_weight(weight)
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .hover(move |style| {
            if state == NavState::Active {
                style
            } else {
                style.bg(palette.sidebar_hover())
            }
        })
        .on_click(on_click)
        .child(icon(glyph, 14.0, palette.text))
        .child(div().flex_1().min_w_0().truncate().child(label))
}
