//! Edge-to-edge comic canvas: matte, fit/zoom/pan, hotspots, and error view.

use std::sync::Arc;

use gpui::{
    div, img, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, ObjectFit, ParentElement, ScrollEvent, Styled,
};

use super::{
    canvas_background, fit_page, handle_mouse_down, handle_scroll, reader_back_button,
    slot_width_for_page, u32_to_f32, DisplayPage,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Paint the current page or spread, or a loading placeholder.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    viewport: (f32, f32),
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let Some(session) = app.reader.as_ref() else {
        return div().size_full().into_any_element();
    };
    let bg = canvas_background(session.matte_color, palette);
    let zoom = session.state.zoom;
    let pan = session.state.pan_offset;
    let fit = app.settings.reading.fit;
    let mode = app.settings.reading.mode;
    let scale_factor = session.scale_factor.max(0.01);
    let snap = |v: f32| (v * scale_factor).round() / scale_factor;
    let content = session.content_size(fit, mode);
    let scaled = (content.0 * zoom, content.1 * zoom);
    let swipe_x = session.touch_swipe_offset_x();
    let left = snap((viewport.0 - scaled.0) * 0.5 + pan.0 + swipe_x);
    let top = snap((viewport.1 - scaled.1) * 0.5 + pan.1);

    let pages_in_view = session.pages.len();
    let mut pages_row = div().flex().flex_row().items_center().justify_center();
    for page in &session.pages {
        pages_row = pages_row.child(page_image(
            page,
            viewport,
            fit,
            mode,
            pages_in_view,
            zoom,
            scale_factor,
        ));
    }

    div()
        .id("reader-canvas")
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .size_full()
        .bg(rgb(bg))
        .overflow_hidden()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                handle_mouse_down(this, event, viewport, cx);
            }),
        )
        .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
            handle_scroll(this, event, viewport, cx);
        }))
        .child(
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .child(pages_row),
        )
        .into_any_element()
}

fn page_image(
    page: &DisplayPage,
    viewport: (f32, f32),
    fit: pelta_core::FitMode,
    mode: pelta_core::ReadingMode,
    pages_in_view: usize,
    zoom: f32,
    scale_factor: f32,
) -> impl IntoElement {
    let slot_w = slot_width_for_page(
        viewport.0,
        mode,
        pages_in_view,
        page.natural_width,
        page.natural_height,
    );
    let (w, h) = fit_page(
        u32_to_f32(page.natural_width),
        u32_to_f32(page.natural_height),
        slot_w,
        viewport.1,
        fit,
    );
    let snap = |v: f32| (v * scale_factor).round() / scale_factor;
    img(Arc::clone(&page.image))
        .w(px(snap(w * zoom)))
        .h(px(snap(h * zoom)))
        .object_fit(ObjectFit::Fill)
}

/// Archive-open failure with a Back to Library action.
pub(crate) fn error_view(
    app: &PeltaApp,
    palette: ThemePalette,
    message: &str,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    div()
        .id("reader-error")
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .bg(rgb(palette.bg))
        .text_color(rgb(palette.text))
        .track_focus(&app.reader_focus_handle(cx))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
            this.on_reader_key(event, window, cx);
        }))
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::ReaderOpenFailed)),
        )
        .child(
            div()
                .text_color(rgb(palette.text_muted))
                .child(message.to_owned()),
        )
        .child(reader_back_button(lang, palette, cx))
}
