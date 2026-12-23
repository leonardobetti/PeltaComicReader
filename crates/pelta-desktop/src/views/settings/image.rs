//! Image processing Settings section.

use gpui::{div, px, Context, IntoElement, ParentElement, Styled};
use pelta_core::ScalingMode;

use super::{
    card_row, chip, chip_row, field_label, grouped_card, row_divider, section_group, section_intro,
    toggle_row, ChipState, ToggleState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Render Image Processing settings.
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
            t(lang, Key::SettingsImageTitle),
            t(lang, Key::SettingsImageBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupResampling),
            grouped_card(palette).child(
                card_row()
                    .child(field_label(t(lang, Key::SettingsResampler), palette))
                    .child(
                        chip_row()
                            .child(chip(
                                "settings-scale-none",
                                t(lang, Key::SettingsResamplerNone),
                                if app.settings.image.scaling == ScalingMode::Nothing {
                                    ChipState::Active
                                } else {
                                    ChipState::Idle
                                },
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.set_reader_scaling(ScalingMode::Nothing, cx);
                                }),
                            ))
                            .child(chip(
                                "settings-scale-lanczos",
                                t(lang, Key::SettingsResamplerLanczos),
                                if app.settings.image.scaling == ScalingMode::Lanczos3 {
                                    ChipState::Active
                                } else {
                                    ChipState::Idle
                                },
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.set_reader_scaling(ScalingMode::Lanczos3, cx);
                                }),
                            ))
                            .child(chip(
                                "settings-scale-mitchell",
                                t(lang, Key::SettingsResamplerMitchell),
                                if app.settings.image.scaling == ScalingMode::MitchellNetravali {
                                    ChipState::Active
                                } else {
                                    ChipState::Idle
                                },
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.set_reader_scaling(ScalingMode::MitchellNetravali, cx);
                                }),
                            )),
                    ),
            ),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupCorrections),
            grouped_card(palette)
                .child(toggle_row(
                    "settings-auto-levels",
                    t(lang, Key::SettingsAutoLevels),
                    t(lang, Key::SettingsAutoLevelsCaption),
                    if app.settings.image.auto_levels {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.toggle_reader_auto_levels(cx)),
                ))
                .child(row_divider(palette))
                .child(toggle_row(
                    "settings-auto-contrast",
                    t(lang, Key::SettingsAutoContrast),
                    t(lang, Key::SettingsAutoContrastCaption),
                    if app.settings.image.auto_contrast {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.toggle_reader_auto_contrast(cx)),
                ))
                .child(row_divider(palette))
                .child(toggle_row(
                    "settings-auto-matte",
                    t(lang, Key::SettingsAutoMatte),
                    t(lang, Key::SettingsAutoMatteCaption),
                    if app.settings.image.auto_matte {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.toggle_reader_auto_matte(cx)),
                )),
            palette,
        ))
}
