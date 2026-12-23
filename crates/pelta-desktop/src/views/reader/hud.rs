//! Ultra-minimal auto-hiding reader HUD: back, title, percent, fullscreen, scrubber.

use gpui::{
    canvas, div, px, rgb, Bounds, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Pixels, StatefulInteractiveElement, Styled, Window,
};
use gpui_kit::assets::IconName;

use super::{hud_fill, reading_percent};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::{icon, tabular_nums};
use crate::theme::ThemePalette;

/// Top HUD: back, title, reading percentage, fullscreen.
pub(crate) fn top_bar(
    app: &PeltaApp,
    palette: ThemePalette,
    window: &Window,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let session = app.reader.as_ref();
    let title = session.map_or_else(|| t(lang, Key::ReaderTitle).to_owned(), |s| s.title.clone());
    let (anchor, count) = session.map_or((0, 0), |s| (s.state.anchor_page, s.state.page_count));
    let percent = reading_percent(anchor, count);
    let fullscreen = window.is_fullscreen();
    let fullscreen_label = if fullscreen {
        t(lang, Key::ReaderExitFullscreen)
    } else {
        t(lang, Key::ReaderFullscreen)
    };
    let fullscreen_icon = if fullscreen {
        IconName::Minimize
    } else {
        IconName::Maximize
    };

    div()
        .id("reader-hud-top")
        .occlude()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(16.0))
        .py(px(10.0))
        .bg(hud_fill(palette))
        .border_b_1()
        .border_color(rgb(palette.border))
        .text_color(rgb(palette.text))
        .child(hud_icon_button(
            "reader-back",
            IconName::ArrowLeft,
            t(lang, Key::ReaderBack),
            palette,
            cx,
            |this, _, cx| this.close_reader(cx),
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(title),
        )
        .child(
            div()
                .min_w(px(48.0))
                .text_right()
                .font_features(tabular_nums())
                .text_color(rgb(palette.text_muted))
                .child(format!("{percent}%")),
        )
        .child(hud_icon_button(
            "reader-fullscreen",
            fullscreen_icon,
            fullscreen_label,
            palette,
            cx,
            crate::app::PeltaApp::toggle_reader_fullscreen,
        ))
}

/// Bottom HUD: slim scrubber in a 40px hit container.
pub(crate) fn bottom_bar(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let session = app.reader.as_ref();
    let count = session.map_or(0, |s| s.state.page_count);
    let anchor = session.map_or(0, |s| s.state.anchor_page);
    let ratio = if count <= 1 {
        0.0
    } else {
        u16_ratio(anchor, count.saturating_sub(1))
    };
    let bounds_cell = session.map(|s| std::rc::Rc::clone(&s.scrubber_bounds));

    div()
        .id("reader-hud-bottom")
        .occlude()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .px(px(16.0))
        .bg(hud_fill(palette))
        .border_t_1()
        .border_color(rgb(palette.border))
        .child(scrubber(count, ratio, bounds_cell, palette, cx))
}

fn scrubber(
    count: usize,
    ratio: f32,
    bounds_cell: Option<std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>>,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let fill_pct = (ratio * 100.0).clamp(0.0, 100.0);
    let thumb_left = fill_pct;
    let capture = bounds_cell;
    div()
        .id("reader-scrubber")
        .relative()
        .w_full()
        .h(px(40.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                jump_from_scrubber_pos(this, f32::from(event.position.x), count, cx);
            }),
        )
        .on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                if event.dragging() {
                    jump_from_scrubber_pos(this, f32::from(event.position.x), count, cx);
                }
            }),
        )
        .child(
            canvas(
                move |bounds, _, _| {
                    if let Some(cell) = capture.as_ref() {
                        cell.set(Some(bounds));
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(4.0))
                .rounded(px(999.0))
                .bg(rgb(palette.progress_track))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(fill_pct / 100.0))
                        .rounded(px(999.0))
                        .bg(rgb(palette.progress_fill)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(-4.0))
                        .left(gpui::relative((thumb_left / 100.0).clamp(0.0, 1.0)))
                        .ml(px(-6.0))
                        .w(px(12.0))
                        .h(px(12.0))
                        .rounded(px(999.0))
                        .bg(rgb(palette.progress_fill))
                        .border_1()
                        .border_color(rgb(palette.surface_elevated)),
                ),
        )
}

fn jump_from_scrubber_pos(
    app: &mut PeltaApp,
    x: f32,
    count: usize,
    cx: &mut Context<'_, PeltaApp>,
) {
    if count == 0 {
        return;
    }
    let Some(bounds) = app
        .reader
        .as_ref()
        .and_then(|session| session.scrubber_bounds.get())
    else {
        return;
    };
    let page = super::page_from_scrubber_x(x, bounds, count);
    app.reader_go_to(page, cx);
}

fn hud_icon_button(
    id: &'static str,
    glyph: IconName,
    label: &'static str,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
    on_click: impl Fn(&mut PeltaApp, &mut Window, &mut Context<'_, PeltaApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .min_h(px(40.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
        .child(icon(glyph, 16.0, palette.text))
        .child(label)
}

fn u16_ratio(numer: usize, denom: usize) -> f32 {
    if denom == 0 {
        return 0.0;
    }
    let n = f32::from(u16::try_from(numer).unwrap_or(u16::MAX));
    let d = f32::from(u16::try_from(denom).unwrap_or(u16::MAX));
    (n / d).clamp(0.0, 1.0)
}
