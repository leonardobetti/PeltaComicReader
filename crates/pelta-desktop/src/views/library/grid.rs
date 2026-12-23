//! Chunky cover grid of folder stacks and comic cards.

use std::path::PathBuf;

use gpui::{
    div, img, prelude::*, px, rgb, rgba, Context, FontWeight, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use pelta_core::{ComicRecord, FolderSummary, LibraryNode};

use super::{card_overflow_menu, ellipsis_button, page_badge, progress_ratio, OverflowMenu};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::tabular_nums;
use crate::theme::ThemePalette;

const CARD_WIDTH: f32 = 148.0;
const COVER_HEIGHT: f32 = 222.0;

/// Render the responsive cover grid.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    nodes: &[LibraryNode],
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let mut grid = div().flex().flex_wrap().gap(px(16.0));
    for node in nodes {
        grid = match node {
            LibraryNode::Folder(folder) => grid.child(folder_card(app, folder, palette, cx)),
            LibraryNode::Comic(comic) => grid.child(comic_card(app, comic, palette, cx)),
        };
    }
    grid
}

fn folder_card(
    app: &PeltaApp,
    folder: &FolderSummary,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let rel = folder.rel_path.clone();
    let cover = folder
        .cover_comic_id
        .and_then(|id| app.library_view.thumb_paths.get(&id).cloned());
    let lang = app.prefs.language;
    let count = format!("{} {}", folder.item_count, t(lang, Key::LibraryItems));
    div()
        .id(SharedString::from(format!("stack-{}", folder.rel_path)))
        .w(px(CARD_WIDTH))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.show_folder(rel.clone(), cx);
        }))
        .child(stack_cover(cover, palette, &count))
        .child(
            div()
                .h(px(36.0))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .line_clamp(2)
                .child(folder.name.clone()),
        )
}

fn stack_cover(cover: Option<PathBuf>, palette: ThemePalette, count: &str) -> impl IntoElement {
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
                .rounded(px(10.0))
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
                .rounded(px(10.0))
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
        .child(
            div()
                .absolute()
                .bottom(px(8.0))
                .right(px(8.0))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(999.0))
                .bg(rgb(palette.accent))
                .text_color(rgb(palette.accent_fg))
                .text_xs()
                .font_features(tabular_nums())
                .child(count.to_owned()),
        )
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
    let badge = page_badge(lang, comic.status, comic.current_page, comic.page_count);
    let ratio = progress_ratio(comic.current_page, comic.page_count);
    let title = comic.title.clone();
    let rel = comic.rel_path.clone();
    let format = comic.format.to_uppercase();
    let menu_open = app.library_view.open_card_menu == Some(comic_id);
    let group = SharedString::from(format!("comic-card-{comic_id}"));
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
                    Some(&(ratio, group)),
                ))
                .child(
                    div()
                        .absolute()
                        .top(px(8.0))
                        .left(px(8.0))
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .bg(rgba(0x0000_00a6))
                        .text_color(rgb(0x00ff_ffff))
                        .text_xs()
                        .font_features(tabular_nums())
                        .child(badge),
                )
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
                        palette,
                        lang,
                        cx,
                    ))
                }),
        )
        .child(
            div()
                .h(px(36.0))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .line_clamp(2)
                .child(title),
        )
}

fn cover_face(
    thumb: Option<PathBuf>,
    palette: ThemePalette,
    format: Option<String>,
    title: Option<String>,
    width: f32,
    height: f32,
    progress: Option<&(f32, SharedString)>,
) -> impl IntoElement {
    let mut face = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(10.0))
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
    if let Some((ratio, _)) = progress {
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
