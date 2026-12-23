//! Compact list view of folder stacks and comics.

use gpui::{
    div, img, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use pelta_core::{ComicRecord, FolderSummary, LibraryNode};

use super::{page_badge, progress_ratio};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Render compact library rows.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    nodes: &[LibraryNode],
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let mut rows = div().flex().flex_col().gap(px(8.0));
    for node in nodes {
        rows = match node {
            LibraryNode::Folder(folder) => rows.child(folder_row(folder, palette, cx)),
            LibraryNode::Comic(comic) => rows.child(comic_row(app, comic, palette, cx)),
        };
    }
    rows
}

fn folder_row(
    folder: &FolderSummary,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let rel = folder.rel_path.clone();
    div()
        .id(SharedString::from(format!(
            "list-stack-{}",
            folder.rel_path
        )))
        .flex()
        .items_center()
        .gap(px(12.0))
        .p(px(8.0))
        .rounded(px(10.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_elevated)))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.show_folder(rel.clone(), cx);
        }))
        .child(thumb_placeholder(palette))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(folder.name.clone()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(folder.rel_path.clone()),
                ),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(folder.item_count.to_string()),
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
    let badge = page_badge(lang, comic.status, comic.current_page, comic.page_count);
    let ratio = progress_ratio(comic.current_page, comic.page_count);
    let rel = comic.rel_path.clone();
    let title = comic.title.clone();
    let folder = parent_folder(&comic.rel_path);
    div()
        .id(SharedString::from(format!("list-comic-{comic_id}")))
        .flex()
        .items_center()
        .gap(px(12.0))
        .p(px(8.0))
        .rounded(px(10.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .id(SharedString::from(format!("list-open-{comic_id}")))
                .flex()
                .flex_1()
                .items_center()
                .gap(px(12.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_library_comic(comic_id, path.clone(), cx);
                }))
                .child(list_thumb(thumb, palette, &comic.format))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .child(comic.title.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(8.0))
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(folder)
                                .child(comic.format.to_uppercase()),
                        )
                        .child(progress_track(ratio, palette)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(badge),
                ),
        )
        .child(row_button(
            SharedString::from(format!("list-move-{comic_id}")),
            t(lang, Key::LibraryMove),
            palette,
            cx.listener({
                let rel = rel.clone();
                let title = title.clone();
                move |this, _, _, cx| {
                    this.open_move_dialog(comic_id, rel.clone(), title.clone(), cx);
                }
            }),
        ))
        .child(row_button(
            SharedString::from(format!("list-trash-{comic_id}")),
            t(lang, Key::LibraryTrash),
            palette,
            cx.listener(move |this, _, _, cx| {
                this.open_trash_dialog(rel.clone(), title.clone(), cx);
            }),
        ))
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
        .rounded(px(4.0))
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
        .rounded(px(4.0))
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

fn row_button(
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
        .border_1()
        .border_color(rgb(palette.border))
        .text_xs()
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}
