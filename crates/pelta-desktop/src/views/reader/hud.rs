//! Auto-hiding translucent top and bottom reader HUD.

#![expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "viewport pixel math is inherently f32 and integer"
)]

use gpui::{
    div, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window,
};
use pelta_core::{FitMode, ReadingDirection, ReadingMode};

use super::{hud_fill, toggle_direction, toggle_mode, ZOOM_DEFAULT};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Top HUD: back, title, page counter, mode toggles, controls, fullscreen.
pub(crate) fn top_bar(
    app: &PeltaApp,
    palette: ThemePalette,
    window: &Window,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let session = app.reader.as_ref();
    let title = session.map_or_else(|| t(lang, Key::ReaderTitle).to_owned(), |s| s.title.clone());
    let (page, count) = session.map_or((0, 0), |s| {
        (s.state.anchor_page.saturating_add(1), s.state.page_count)
    });
    let counter = format!("{page} / {count}");
    let mode_label = match app.settings.reading.mode {
        ReadingMode::SinglePage => t(lang, Key::ReaderSinglePage),
        ReadingMode::TwoPageSpreads => t(lang, Key::ReaderTwoPage),
    };
    let dir_label = match app.settings.reading.direction {
        ReadingDirection::LeftToRight => t(lang, Key::ReaderLtr),
        ReadingDirection::RightToLeft => t(lang, Key::ReaderRtl),
    };
    let fit_label = match app.settings.reading.fit {
        FitMode::FitHeight => t(lang, Key::ReaderFitHeight),
        FitMode::FitWidth => t(lang, Key::ReaderFitWidth),
        FitMode::Original => t(lang, Key::ReaderOriginal),
    };
    let fullscreen_label = if window.is_fullscreen() {
        t(lang, Key::ReaderExitFullscreen)
    } else {
        t(lang, Key::ReaderFullscreen)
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
        .text_color(rgb(palette.text))
        .child(hud_button(
            "reader-back",
            t(lang, Key::ReaderBack),
            palette,
            cx,
            |this, _, cx| this.close_reader(cx),
        ))
        .child(
            div()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(div().text_color(rgb(palette.text_muted)).child(counter))
        .child(hud_button(
            "reader-mode",
            mode_label,
            palette,
            cx,
            |this, _, cx| {
                let mode = toggle_mode(this.settings.reading.mode);
                this.set_reader_mode(mode, cx);
            },
        ))
        .child(hud_button(
            "reader-direction",
            dir_label,
            palette,
            cx,
            |this, _, cx| {
                let direction = toggle_direction(this.settings.reading.direction);
                this.set_reader_direction(direction, cx);
            },
        ))
        .child(hud_button(
            "reader-fit",
            fit_label,
            palette,
            cx,
            |this, _, cx| {
                let fit = super::next_fit(this.settings.reading.fit);
                this.set_reader_fit(fit, cx);
            },
        ))
        .child(hud_button(
            "reader-controls",
            t(lang, Key::ReaderControls),
            palette,
            cx,
            |this, _, cx| this.toggle_reader_controls(cx),
        ))
        .child(hud_button(
            "reader-fullscreen",
            fullscreen_label,
            palette,
            cx,
            crate::app::PeltaApp::toggle_reader_fullscreen,
        ))
}

/// Bottom HUD: previous / next, scrubber, and mode badge.
pub(crate) fn bottom_bar(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let session = app.reader.as_ref();
    let count = session.map_or(0, |s| s.state.page_count);
    let anchor = session.map_or(0, |s| s.state.anchor_page);
    let ratio = if count <= 1 {
        0.0
    } else {
        u16_ratio(anchor, count.saturating_sub(1))
    };
    let badge = format!(
        "{} · {}",
        match app.settings.reading.mode {
            ReadingMode::SinglePage => t(lang, Key::ReaderSinglePage),
            ReadingMode::TwoPageSpreads => t(lang, Key::ReaderTwoPage),
        },
        match app.settings.reading.direction {
            ReadingDirection::LeftToRight => t(lang, Key::ReaderLtr),
            ReadingDirection::RightToLeft => t(lang, Key::ReaderRtl),
        }
    );
    let zoom = session.map_or(ZOOM_DEFAULT, |s| s.state.zoom);
    let zoom_label = format!("{:.0}%", zoom * 100.0);

    div()
        .id("reader-hud-bottom")
        .occlude()
        .absolute()
        .bottom(px(0.0))
        .left(px(0.0))
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .px(px(16.0))
        .py(px(10.0))
        .bg(hud_fill(palette))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(hud_button(
                    "reader-prev",
                    t(lang, Key::ReaderPrev),
                    palette,
                    cx,
                    |this, _, cx| this.reader_prev(cx),
                ))
                .child(scrubber(anchor, count, ratio, palette, cx))
                .child(hud_button(
                    "reader-next",
                    t(lang, Key::ReaderNext),
                    palette,
                    cx,
                    |this, _, cx| this.reader_next(cx),
                )),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .text_color(rgb(palette.text_muted))
                .child(badge)
                .child(zoom_label),
        )
}

fn scrubber(
    anchor: usize,
    count: usize,
    ratio: f32,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let fill_pct = (ratio * 100.0).clamp(0.0, 100.0);
    div()
        .id("reader-scrubber")
        .flex_1()
        .h(px(10.0))
        .rounded(px(6.0))
        .bg(rgb(palette.progress_track))
        .cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                jump_from_scrubber(this, event, window, count, cx);
            }),
        )
        .on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, window, cx| {
                if event.dragging() {
                    jump_from_scrubber_pos(this, f32::from(event.position.x), window, count, cx);
                }
            }),
        )
        .child(
            div()
                .h_full()
                .w(gpui::relative(fill_pct / 100.0))
                .rounded(px(6.0))
                .bg(rgb(palette.progress_fill)),
        )
        .child(div().absolute().opacity(0.0).child(format!("{anchor}")))
}

fn jump_from_scrubber(
    app: &mut PeltaApp,
    event: &gpui::MouseDownEvent,
    window: &Window,
    count: usize,
    cx: &mut Context<'_, PeltaApp>,
) {
    jump_from_scrubber_pos(app, f32::from(event.position.x), window, count, cx);
}

fn jump_from_scrubber_pos(
    app: &mut PeltaApp,
    x: f32,
    window: &Window,
    count: usize,
    cx: &mut Context<'_, PeltaApp>,
) {
    if count == 0 {
        return;
    }
    let width = f32::from(window.viewport_size().width).max(1.0);
    // The scrubber sits between Prev and Next with 16px padding; approximate
    // using the window width so a drag still maps across the comic.
    let ratio = (x / width).clamp(0.0, 1.0);
    let last = count.saturating_sub(1);
    let page = f32_to_page(ratio, last);
    app.reader_go_to(page, cx);
}

fn hud_button(
    id: &'static str,
    label: &'static str,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
    on_click: impl Fn(&mut PeltaApp, &mut Window, &mut Context<'_, PeltaApp>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .cursor_pointer()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(rgb(palette.surface_elevated))
        .text_color(rgb(palette.text))
        .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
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

fn f32_to_page(ratio: f32, last: usize) -> usize {
    let last_f = f32::from(u16::try_from(last).unwrap_or(u16::MAX));
    let page = (ratio * last_f).round();
    usize::from(u16::try_from(page as i32).unwrap_or(0))
}
