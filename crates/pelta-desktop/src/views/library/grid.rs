//! Chunky cover grid of folder stacks and comic cards.

use std::path::PathBuf;

use gpui::{
    div, img, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use pelta_core::{ComicRecord, FolderSummary, LibraryNode};

use super::{page_badge, progress_ratio};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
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
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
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
        .child(cover_face(cover, palette, None, None))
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
    div()
        .w(px(CARD_WIDTH))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .id(SharedString::from(format!("comic-{comic_id}")))
                .relative()
                .cursor_pointer()
                .hover(|style| style.border_color(rgb(palette.accent)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_library_comic(comic_id, path.clone(), cx);
                }))
                .child(cover_face(
                    thumb,
                    palette,
                    Some(format),
                    Some(comic.title.clone()),
                ))
                .child(
                    div()
                        .absolute()
                        .bottom(px(0.0))
                        .left(px(0.0))
                        .child(progress_bar(ratio, palette)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(8.0))
                        .left(px(8.0))
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .bg(rgb(palette.surface))
                        .text_xs()
                        .child(badge),
                ),
        )
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .line_clamp(2)
                .child(title.clone()),
        )
        .child(card_actions(comic_id, rel, title, palette, lang, cx))
}

fn cover_face(
    thumb: Option<PathBuf>,
    palette: ThemePalette,
    format: Option<String>,
    title: Option<String>,
) -> impl IntoElement {
    let mut face = div()
        .relative()
        .w(px(CARD_WIDTH))
        .h(px(COVER_HEIGHT))
        .rounded(px(10.0))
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
    face
}

fn progress_bar(ratio: f32, palette: ThemePalette) -> impl IntoElement {
    let fill = (CARD_WIDTH * ratio).max(0.0);
    div()
        .w(px(CARD_WIDTH))
        .h(px(4.0))
        .bg(rgb(palette.progress_track))
        .child(div().h(px(4.0)).w(px(fill)).bg(rgb(palette.progress_fill)))
}

fn card_actions(
    comic_id: i64,
    rel_path: String,
    title: String,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let move_rel = rel_path.clone();
    let trash_rel = rel_path;
    let move_title = title.clone();
    let trash_title = title;
    div()
        .flex()
        .gap(px(6.0))
        .child(mini_button(
            SharedString::from(format!("move-{comic_id}")),
            t(lang, Key::LibraryMove),
            palette,
            cx.listener(move |this, _, _, cx| {
                this.open_move_dialog(comic_id, move_rel.clone(), move_title.clone(), cx);
            }),
        ))
        .child(mini_button(
            SharedString::from(format!("trash-{comic_id}")),
            t(lang, Key::LibraryTrash),
            palette,
            cx.listener(move |this, _, _, cx| {
                this.open_trash_dialog(trash_rel.clone(), trash_title.clone(), cx);
            }),
        ))
}

fn mini_button(
    id: SharedString,
    label: &'static str,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .text_xs()
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}
