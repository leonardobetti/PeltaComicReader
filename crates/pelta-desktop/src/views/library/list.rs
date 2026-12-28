//! Virtualized compact list view of folder stacks and comics.

use std::ops::Range;
use std::sync::Arc;

use gpui::{
    div, img, prelude::*, px, rgb, uniform_list, AnyElement, Context, FontWeight,
    InteractiveElement, IntoElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled,
};
use pelta_core::{ComicRecord, FolderSummary, LibraryNode, ReadStatus};

use super::{
    card_overflow_menu, comic_list_metadata, folder_overflow_menu, list_ellipsis_button,
    progress_ratio, DragGhost, DraggedComic,
};
use crate::app::PeltaApp;
use crate::icons::{icon, tabular_nums};
use crate::theme::ThemePalette;
use gpui_kit::assets::IconName;

const LIST_ROW_HEIGHT: f32 = 74.0;
const LIST_ROW_GAP: f32 = 8.0;

/// Render virtualized compact library rows using GPUI `uniform_list`.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    nodes: Arc<[LibraryNode]>,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let scroll_handle = app.library_view.list_scroll.clone();
    uniform_list(
        "library-list",
        nodes.len(),
        cx.processor(move |this, range: Range<usize>, _window, cx| {
            let mut rows = Vec::with_capacity(range.len());
            for index in range {
                let Some(node) = nodes.get(index) else {
                    continue;
                };
                let row: AnyElement = match node {
                    LibraryNode::Folder(folder) => {
                        folder_row(this, folder, palette, cx).into_any_element()
                    }
                    LibraryNode::Comic(comic) => {
                        comic_row(this, comic, palette, cx).into_any_element()
                    }
                };
                rows.push(div().w_full().pb(px(LIST_ROW_GAP)).child(row));
            }
            rows
        }),
    )
    .size_full()
    .pb(px(24.0))
    .track_scroll(&scroll_handle)
}

fn folder_row(
    app: &PeltaApp,
    folder: &FolderSummary,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let rel = folder.rel_path.clone();
    let menu_rel = folder.rel_path.clone();
    let name = folder.name.clone();
    let menu_open = app.library_view.open_folder_menu.as_deref() == Some(folder.rel_path.as_str());
    div()
        .id(SharedString::from(format!(
            "list-stack-{}",
            folder.rel_path
        )))
        .relative()
        .h(px(LIST_ROW_HEIGHT))
        .w_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(10.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close_card_menu(cx);
            this.show_folder(rel.clone(), cx);
        }))
        .child(thumb_placeholder(palette))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .truncate()
                        .child(folder.name.clone()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .truncate()
                        .child(folder.rel_path.clone()),
                ),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .font_features(tabular_nums())
                .child(folder.item_count.to_string()),
        )
        .child(
            div()
                .relative()
                .child(
                    div()
                        .id(SharedString::from(format!(
                            "list-folder-menu-{}",
                            folder.rel_path
                        )))
                        .w(px(30.0))
                        .h(px(30.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .hover(move |style| style.bg(palette.sidebar_hover()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.toggle_folder_menu(menu_rel.clone(), window, cx);
                        }))
                        .child(icon(IconName::Ellipsis, 15.0, palette.text_muted)),
                )
                .when(menu_open, |el| {
                    el.child(folder_overflow_menu(
                        folder.rel_path.clone(),
                        name.clone(),
                        palette,
                        lang,
                        cx,
                    ))
                }),
        )
}

fn comic_row(
    app: &PeltaApp,
    comic: &ComicRecord,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let comic_id = comic.id;
    let path = app.comic_abs_path(comic);
    let thumb = app.library_view.thumb_paths.get(&comic.id).cloned();
    let ratio = progress_ratio(comic.current_page, comic.page_count);
    let rel = comic.rel_path.clone();
    let title = comic.title.clone();
    let status = comic.status;
    let folder = parent_folder(&comic.rel_path);
    let metadata = comic_list_metadata(comic);
    let meta_line = match metadata {
        Some(meta) => format!("{meta} · {folder} · {}", comic.format.to_uppercase()),
        None => format!("{folder} · {}", comic.format.to_uppercase()),
    };
    let menu_open = app.library_view.open_card_menu == Some(comic_id);
    let drag_payload = DraggedComic {
        rel_path: rel.clone(),
        title: title.clone(),
    };
    div()
        .id(SharedString::from(format!("list-comic-{comic_id}")))
        .relative()
        .h(px(LIST_ROW_HEIGHT))
        .w_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(10.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_drag(drag_payload, move |dragged, _, _, cx| {
            cx.new(|_| DragGhost {
                title: dragged.title.clone(),
                palette,
            })
        })
        .child(
            div()
                .id(SharedString::from(format!("list-open-{comic_id}")))
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(12.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_card_menu(cx);
                    this.open_library_comic(comic_id, path.clone(), cx);
                }))
                .child(list_thumb(thumb, palette, &comic.format))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .truncate()
                                .child(comic.title.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .truncate()
                                .child(meta_line),
                        )
                        .when(status == ReadStatus::Reading, |el| {
                            el.child(progress_track(ratio, palette))
                        }),
                ),
        )
        .child(
            div()
                .relative()
                .child(list_ellipsis_button(
                    SharedString::from(format!("list-menu-{comic_id}")),
                    comic_id,
                    if menu_open {
                        super::OverflowMenu::Open
                    } else {
                        super::OverflowMenu::Closed
                    },
                    cx,
                ))
                .when(menu_open, |el| {
                    el.child(card_overflow_menu(
                        comic_id, rel, title, status, palette, lang, cx,
                    ))
                }),
        )
}

fn parent_folder(rel_path: &str) -> String {
    rel_path
        .rsplit_once('/')
        .map_or_else(|| "/".to_owned(), |(folder, _)| folder.to_owned())
}

fn list_thumb(
    thumb: Option<std::path::PathBuf>,
    palette: ThemePalette,
    format: &str,
) -> impl IntoElement {
    let mut face = div()
        .w(px(36.0))
        .h(px(52.0))
        .rounded(px(2.0))
        .overflow_hidden()
        .bg(rgb(palette.sidebar_bg))
        .border_1()
        .border_color(rgb(palette.border));
    if let Some(path) = thumb {
        face = face.child(img(path).size_full().object_fit(ObjectFit::Cover));
    } else {
        face = face.child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .child(format.to_uppercase()),
        );
    }
    face
}

fn thumb_placeholder(palette: ThemePalette) -> impl IntoElement {
    div()
        .w(px(36.0))
        .h(px(52.0))
        .rounded(px(2.0))
        .bg(rgb(palette.sidebar_bg))
        .border_1()
        .border_color(rgb(palette.border))
}

fn progress_track(ratio: f32, palette: ThemePalette) -> impl IntoElement {
    div()
        .w_full()
        .h(px(4.0))
        .rounded(px(2.0))
        .bg(rgb(palette.progress_track))
        .child(
            div()
                .h(px(4.0))
                .w(gpui::relative(ratio))
                .rounded(px(2.0))
                .bg(rgb(palette.progress_fill)),
        )
}
