//! Reading Settings section.

use gpui::{div, px, Context, IntoElement, ParentElement, Styled};
use pelta_core::{FitMode, ReadingDirection, ReadingMode};

use super::{
    field_label, grouped_card, horizontal_row, row_divider, section_group, section_intro,
    segment_item, segmented_control, ChipState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Render Reading settings.
pub(super) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(section_intro(
            t(lang, Key::SettingsReadingTitle),
            t(lang, Key::SettingsReadingBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsReading),
            grouped_card(palette)
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsPageLayout), palette))
                        .child(
                            segmented_control(palette)
                                .child(segment_item(
                                    "settings-single",
                                    t(lang, Key::SettingsSinglePage),
                                    if app.settings.reading.mode == ReadingMode::SinglePage {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_mode(ReadingMode::SinglePage, cx);
                                    }),
                                ))
                                .child(segment_item(
                                    "settings-spread",
                                    t(lang, Key::SettingsTwoPage),
                                    if app.settings.reading.mode == ReadingMode::TwoPageSpreads {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_mode(ReadingMode::TwoPageSpreads, cx);
                                    }),
                                )),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsDirection), palette))
                        .child(
                            segmented_control(palette)
                                .child(segment_item(
                                    "settings-ltr",
                                    t(lang, Key::SettingsLtr),
                                    if app.settings.reading.direction
                                        == ReadingDirection::LeftToRight
                                    {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_direction(
                                            ReadingDirection::LeftToRight,
                                            cx,
                                        );
                                    }),
                                ))
                                .child(segment_item(
                                    "settings-rtl",
                                    t(lang, Key::SettingsRtl),
                                    if app.settings.reading.direction
                                        == ReadingDirection::RightToLeft
                                    {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_direction(
                                            ReadingDirection::RightToLeft,
                                            cx,
                                        );
                                    }),
                                )),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsFitMode), palette))
                        .child(
                            segmented_control(palette)
                                .child(segment_item(
                                    "settings-fit-h",
                                    t(lang, Key::SettingsFitHeight),
                                    if app.settings.reading.fit == FitMode::FitHeight {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_fit(FitMode::FitHeight, cx);
                                    }),
                                ))
                                .child(segment_item(
                                    "settings-fit-w",
                                    t(lang, Key::SettingsFitWidth),
                                    if app.settings.reading.fit == FitMode::FitWidth {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_fit(FitMode::FitWidth, cx);
                                    }),
                                ))
                                .child(segment_item(
                                    "settings-fit-o",
                                    t(lang, Key::SettingsOriginal),
                                    if app.settings.reading.fit == FitMode::Original {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_reader_fit(FitMode::Original, cx);
                                    }),
                                )),
                        ),
                ),
            palette,
        ))
}
