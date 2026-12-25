//! Image processing Settings section.

use gpui::{div, px, Context, IntoElement, ParentElement, Styled};
use pelta_core::ScalingMode;

use super::{
    grouped_card, row_divider, section_group, section_intro, toggle_row, ToggleState,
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
            grouped_card(palette)
                .child(toggle_row(
                    "settings-scale-none",
                    t(lang, Key::SettingsResamplerNone),
                    t(lang, Key::SettingsResamplerNoneCaption),
                    if app.settings.image.scaling == ScalingMode::Nothing {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| {
                        this.set_reader_scaling(ScalingMode::Nothing, cx);
                    }),
                ))
                .child(row_divider(palette))
                .child(toggle_row(
                    "settings-scale-lanczos",
                    t(lang, Key::SettingsResamplerLanczos),
                    t(lang, Key::SettingsResamplerLanczosCaption),
                    if app.settings.image.scaling == ScalingMode::Lanczos3 {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| {
                        let next = if this.settings.image.scaling == ScalingMode::Lanczos3 {
                            ScalingMode::Nothing
                        } else {
                            ScalingMode::Lanczos3
                        };
                        this.set_reader_scaling(next, cx);
                    }),
                ))
                .child(row_divider(palette))
                .child(toggle_row(
                    "settings-scale-mitchell",
                    t(lang, Key::SettingsResamplerMitchell),
                    t(lang, Key::SettingsResamplerMitchellCaption),
                    if app.settings.image.scaling == ScalingMode::MitchellNetravali {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| {
                        let next = if this.settings.image.scaling == ScalingMode::MitchellNetravali
                        {
                            ScalingMode::Nothing
                        } else {
                            ScalingMode::MitchellNetravali
                        };
                        this.set_reader_scaling(next, cx);
                    }),
                )),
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
