//! Virtualized chunky cover grid of folder stacks and comic cards.

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    div, img, prelude::*, px, rgb, uniform_list, Context, FontWeight, InteractiveElement,
    IntoElement, ObjectFit, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    Window,
};
use pelta_core::{ComicRecord, FolderSummary, LibraryNode, ReadStatus};

use super::{
    card_overflow_menu, comic_card_subtitle, ellipsis_button, folder_ellipsis_button,
    folder_overflow_menu, progress_ratio, DragGhost, DraggedComic, OverflowMenu,
};
use crate::app::PeltaApp;
use crate::theme::ThemePalette;
use crate::views::sidebar::SIDEBAR_WIDTH;

const CARD_WIDTH: f32 = 148.0;
const COVER_HEIGHT: f32 = 222.0;
const CARD_GAP: f32 = 16.0;
const BODY_H_PADDING: f32 = 76.0;

/// Number of cover columns that fit inside `available_width`.
#[must_use]
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "column count is floored and clamped to >= 1.0 before usize conversion"
)]
pub(crate) fn grid_columns(available_width: f32) -> usize {
    let clamped = available_width.max(CARD_WIDTH);
    ((clamped + CARD_GAP) / (CARD_WIDTH + CARD_GAP))
        .floor()
        .max(1.0) as usize
}

/// Number of virtualized rows needed for `item_count` cards at `columns` per row.
#[must_use]
pub(crate) fn grid_row_count(item_count: usize, columns: usize) -> usize {
    let cols = columns.max(1);
    item_count.div_ceil(cols)
}

/// Render the virtualized, row-grouped cover grid.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    window: &Window,
    nodes: Arc<[LibraryNode]>,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let available_width = f32::from(window.viewport_size().width) - SIDEBAR_WIDTH - BODY_H_PADDING;
    let columns = grid_columns(available_width);
    let row_count = grid_row_count(nodes.len(), columns);
    let scroll_handle = app.library_view.grid_scroll.clone();

    uniform_list(
        "library-grid",
        row_count,
        cx.processor(move |this, range: Range<usize>, _window, cx| {
            let mut rows = Vec::with_capacity(range.len());
            for row_idx in range {
                let start = row_idx.saturating_mul(columns);
                let end = start.saturating_add(columns).min(nodes.len());
                let mut row = div()
                    .w_full()
                    .pb(px(CARD_GAP))
                    .flex()
                    .flex_row()
                    .gap(px(CARD_GAP));
                if let Some(slice) = nodes.get(start..end) {
                    for node in slice {
                        row = match node {
                            LibraryNode::Folder(folder) => {
                                row.child(folder_card(this, folder, palette, cx))
                            }
                            LibraryNode::Comic(comic) => {
                                row.child(comic_card(this, comic, palette, cx))
                            }
                        };
                    }
                }
                rows.push(row);
            }
            rows
        }),
    )
    .size_full()
    .pb(px(24.0))
    .track_scroll(&scroll_handle)
}

fn folder_card(
    app: &PeltaApp,
    folder: &FolderSummary,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let rel = folder.rel_path.clone();
    let name = folder.name.clone();
    let cover = folder
        .cover_comic_id
        .and_then(|id| app.library_view.thumb_paths.get(&id).cloned());
    let menu_open = app.library_view.open_folder_menu.as_deref() == Some(folder.rel_path.as_str());
    div()
        .id(SharedString::from(format!("stack-{}", folder.rel_path)))
        .relative()
        .w(px(CARD_WIDTH))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close_card_menu(cx);
            this.show_folder(rel.clone(), cx);
        }))
        .child(
            div()
                .relative()
                .child(stack_cover(cover, palette))
                .child(folder_ellipsis_button(
                    SharedString::from(format!("folder-menu-{}", folder.rel_path)),
                    folder.rel_path.clone(),
                    if menu_open {
                        OverflowMenu::Open
                    } else {
                        OverflowMenu::Closed
                    },
                    cx,
                ))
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
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .w_full()
                        .h(px(38.0))
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .font_weight(FontWeight::MEDIUM)
                        .overflow_hidden()
                        .line_clamp(2)
                        .child(format!("{} ({})", folder.name, folder.item_count)),
                )
                .child(div().h(px(16.0))),
        )
}

fn stack_cover(cover: Option<PathBuf>, palette: ThemePalette) -> impl IntoElement {
    div()
        .relative()
        .w(px(CARD_WIDTH))
        .h(px(COVER_HEIGHT))
        .child(
            div()
                .absolute()
                .top(px(8.0))
                .left(px(8.0))
                .w(px(CARD_WIDTH - 8.0))
                .h(px(COVER_HEIGHT - 8.0))
                .rounded(px(2.0))
                .bg(rgb(palette.sidebar_bg))
                .border_1()
                .border_color(rgb(palette.border)),
        )
        .child(
            div()
                .absolute()
                .top(px(4.0))
                .left(px(4.0))
                .w(px(CARD_WIDTH - 8.0))
                .h(px(COVER_HEIGHT - 8.0))
                .rounded(px(2.0))
                .bg(rgb(palette.surface_elevated))
                .border_1()
                .border_color(rgb(palette.border)),
        )
        .child(cover_face(
            cover,
            palette,
            None,
            None,
            CARD_WIDTH - 8.0,
            COVER_HEIGHT - 8.0,
            None,
        ))
}

fn comic_card(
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
    let title = comic.title.clone();
    let rel = comic.rel_path.clone();
    let status = comic.status;
    let subtitle = comic_card_subtitle(comic);
    let format = comic.format.to_uppercase();
    let menu_open = app.library_view.open_card_menu == Some(comic_id);
    let group = SharedString::from(format!("comic-card-{comic_id}"));
    let show_progress = comic.status == ReadStatus::Reading;
    let progress = show_progress.then_some(ratio);
    let drag_payload = DraggedComic {
        rel_path: rel.clone(),
        title: title.clone(),
    };
    div()
        .w(px(CARD_WIDTH))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .id(SharedString::from(format!("comic-{comic_id}")))
                .group(group.clone())
                .relative()
                .cursor_pointer()
                .on_drag(drag_payload, move |dragged, _, _, cx| {
                    cx.new(|_| DragGhost {
                        title: dragged.title.clone(),
                        palette,
                    })
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_card_menu(cx);
                    this.open_library_comic(comic_id, path.clone(), cx);
                }))
                .child(cover_face(
                    thumb,
                    palette,
                    Some(format),
                    Some(comic.title.clone()),
                    CARD_WIDTH,
                    COVER_HEIGHT,
                    Some(&(progress, group)),
                ))
                .child(ellipsis_button(
                    SharedString::from(format!("comic-menu-{comic_id}")),
                    comic_id,
                    if menu_open {
                        OverflowMenu::Open
                    } else {
                        OverflowMenu::Closed
                    },
                    cx,
                ))
                .when(menu_open, |el| {
                    el.child(card_overflow_menu(
                        comic_id,
                        rel.clone(),
                        title.clone(),
                        status,
                        palette,
                        lang,
                        cx,
                    ))
                }),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .w_full()
                        .h(px(38.0))
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .font_weight(FontWeight::MEDIUM)
                        .overflow_hidden()
                        .line_clamp(2)
                        .child(title),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(16.0))
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .truncate()
                        .child(subtitle.unwrap_or_default()),
                ),
        )
}

fn cover_face(
    thumb: Option<PathBuf>,
    palette: ThemePalette,
    format: Option<String>,
    title: Option<String>,
    width: f32,
    height: f32,
    progress: Option<&(Option<f32>, SharedString)>,
) -> impl IntoElement {
    let mut face = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(2.0))
        .overflow_hidden()
        .bg(rgb(palette.sidebar_bg))
        .border_1()
        .border_color(rgb(palette.border));
    if let Some((_, group)) = progress {
        face = face.group_hover(group.clone(), |style| {
            style.border_color(rgb(palette.accent))
        });
    }
    if let Some(path) = thumb {
        face = face.child(img(path).size_full().object_fit(ObjectFit::Cover));
    } else {
        face = face.child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .px(px(10.0))
                .when_some(format, |el, format| {
                    el.child(
                        div()
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(6.0))
                            .bg(rgb(palette.surface))
                            .text_xs()
                            .child(format),
                    )
                })
                .when_some(title, |el, title| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette.text_muted))
                            .line_clamp(3)
                            .child(title),
                    )
                }),
        );
    }
    if let Some((Some(ratio), _)) = progress {
        face = face.child(
            div()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .child(progress_bar(*ratio, width, palette)),
        );
    }
    face
}

fn progress_bar(ratio: f32, width: f32, palette: ThemePalette) -> impl IntoElement {
    let fill = (width * ratio).max(0.0);
    div()
        .w(px(width))
        .h(px(4.0))
        .bg(rgb(palette.progress_track))
        .child(div().h(px(4.0)).w(px(fill)).bg(rgb(palette.progress_fill)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_columns_and_row_count_scale_with_viewport() {
        assert_eq!(grid_columns(100.0), 1);
        assert_eq!(grid_columns(832.0), 5);
        assert_eq!(grid_columns(1332.0), 8);
        assert_eq!(grid_row_count(0, 5), 0);
        assert_eq!(grid_row_count(1, 5), 1);
        assert_eq!(grid_row_count(5, 5), 1);
        assert_eq!(grid_row_count(6, 5), 2);
        assert_eq!(grid_row_count(2000, 5), 400);
    }
}
