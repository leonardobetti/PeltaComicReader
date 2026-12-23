//! Floating reader settings popover with live image-processing controls.

use gpui::{
    div, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
};
use pelta_core::{FitMode, ReadingDirection, ReadingMode, ScalingMode};

use super::{hud_fill, next_scaling};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Reader settings popover anchored under the top HUD.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let settings = &app.settings;
    div()
        .id("reader-controls")
        .occlude()
        .absolute()
        .top(px(56.0))
        .right(px(16.0))
        .w(px(280.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(hud_fill(palette))
        .border_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::ReaderControls)),
        )
        .child(choice_row(
            "ctrl-single",
            t(lang, Key::ReaderSinglePage),
            match settings.reading.mode {
                ReadingMode::SinglePage => ChipTone::Active,
                ReadingMode::TwoPageSpreads => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_mode(ReadingMode::SinglePage, cx),
        ))
        .child(choice_row(
            "ctrl-spread",
            t(lang, Key::ReaderTwoPage),
            match settings.reading.mode {
                ReadingMode::TwoPageSpreads => ChipTone::Active,
                ReadingMode::SinglePage => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_mode(ReadingMode::TwoPageSpreads, cx),
        ))
        .child(choice_row(
            "ctrl-ltr",
            t(lang, Key::ReaderLtr),
            match settings.reading.direction {
                ReadingDirection::LeftToRight => ChipTone::Active,
                ReadingDirection::RightToLeft => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_direction(ReadingDirection::LeftToRight, cx),
        ))
        .child(choice_row(
            "ctrl-rtl",
            t(lang, Key::ReaderRtl),
            match settings.reading.direction {
                ReadingDirection::RightToLeft => ChipTone::Active,
                ReadingDirection::LeftToRight => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_direction(ReadingDirection::RightToLeft, cx),
        ))
        .child(choice_row(
            "ctrl-fit-h",
            t(lang, Key::ReaderFitHeight),
            match settings.reading.fit {
                FitMode::FitHeight => ChipTone::Active,
                FitMode::FitWidth | FitMode::Original => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_fit(FitMode::FitHeight, cx),
        ))
        .child(choice_row(
            "ctrl-fit-w",
            t(lang, Key::ReaderFitWidth),
            match settings.reading.fit {
                FitMode::FitWidth => ChipTone::Active,
                FitMode::FitHeight | FitMode::Original => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_fit(FitMode::FitWidth, cx),
        ))
        .child(choice_row(
            "ctrl-fit-o",
            t(lang, Key::ReaderOriginal),
            match settings.reading.fit {
                FitMode::Original => ChipTone::Active,
                FitMode::FitHeight | FitMode::FitWidth => ChipTone::Idle,
            },
            palette,
            cx,
            |this, cx| this.set_reader_fit(FitMode::Original, cx),
        ))
        .child(choice_row(
            "ctrl-scale",
            scaling_label(lang, settings.image.scaling),
            ChipTone::Active,
            palette,
            cx,
            |this, cx| {
                let next = next_scaling(this.settings.image.scaling);
                this.set_reader_scaling(next, cx);
            },
        ))
        .child(toggle_row(
            "ctrl-levels",
            t(lang, Key::ReaderAutoLevels),
            if settings.image.auto_levels {
                ChipTone::Active
            } else {
                ChipTone::Idle
            },
            palette,
            cx,
            PeltaApp::toggle_reader_auto_levels,
        ))
        .child(toggle_row(
            "ctrl-contrast",
            t(lang, Key::ReaderAutoContrast),
            if settings.image.auto_contrast {
                ChipTone::Active
            } else {
                ChipTone::Idle
            },
            palette,
            cx,
            PeltaApp::toggle_reader_auto_contrast,
        ))
        .child(toggle_row(
            "ctrl-matte",
            t(lang, Key::ReaderAutoMatte),
            if settings.image.auto_matte {
                ChipTone::Active
            } else {
                ChipTone::Idle
            },
            palette,
            cx,
            PeltaApp::toggle_reader_auto_matte,
        ))
}

/// Visual tone of a settings chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChipTone {
    /// Currently selected.
    Active,
    /// Not selected.
    Idle,
}

fn scaling_label(lang: crate::prefs::Language, scaling: ScalingMode) -> &'static str {
    match scaling {
        ScalingMode::Nothing => t(lang, Key::ReaderScalingNothing),
        ScalingMode::Lanczos3 => t(lang, Key::ReaderScalingLanczos),
        ScalingMode::MitchellNetravali => t(lang, Key::ReaderScalingMitchell),
    }
}

fn choice_row(
    id: &'static str,
    label: &'static str,
    tone: ChipTone,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
    on_click: impl Fn(&mut PeltaApp, &mut Context<'_, PeltaApp>) + 'static,
) -> impl IntoElement {
    let bg = match tone {
        ChipTone::Active => palette.accent,
        ChipTone::Idle => palette.surface_elevated,
    };
    let fg = match tone {
        ChipTone::Active => palette.accent_fg,
        ChipTone::Idle => palette.text,
    };
    div()
        .id(id)
        .cursor_pointer()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .child(label)
}

fn toggle_row(
    id: &'static str,
    label: &'static str,
    tone: ChipTone,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
    on_click: impl Fn(&mut PeltaApp, &mut Context<'_, PeltaApp>) + 'static,
) -> impl IntoElement {
    choice_row(id, label, tone, palette, cx, on_click)
}
