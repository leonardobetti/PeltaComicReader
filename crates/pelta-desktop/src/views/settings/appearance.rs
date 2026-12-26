//! Appearance Settings section.

use gpui::{
    div, px, rgb, AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
};

use super::{
    field_label, grouped_card, horizontal_row, section_group, section_intro, segment_item,
    segmented_control, ChipState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::{AccentColor, NamedAccent, ThemeMode};
use crate::theme::ThemePalette;

/// Render Appearance settings.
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
            t(lang, Key::SettingsAppearanceTitle),
            t(lang, Key::SettingsAppearanceBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupTheme),
            grouped_card(palette)
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsThemeMode), palette))
                        .child(
                            segmented_control(palette)
                                .child(segment_item(
                                    "settings-theme-light",
                                    t(lang, Key::SettingsThemeLight),
                                    if app.prefs.theme_mode == ThemeMode::Light {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_theme_mode(ThemeMode::Light, cx);
                                    }),
                                ))
                                .child(segment_item(
                                    "settings-theme-dark",
                                    t(lang, Key::SettingsThemeDark),
                                    if app.prefs.theme_mode == ThemeMode::Dark {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.set_theme_mode(ThemeMode::Dark, cx);
                                    }),
                                )),
                        ),
                ),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupInterface),
            grouped_card(palette)
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsAccent), palette))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(accent_circle(
                                    "settings-accent-cobalt",
                                    NamedAccent::Cobalt,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_circle(
                                    "settings-accent-coral",
                                    NamedAccent::Coral,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_circle(
                                    "settings-accent-emerald",
                                    NamedAccent::Emerald,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_circle(
                                    "settings-accent-amber",
                                    NamedAccent::Amber,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_circle(
                                    "settings-accent-violet",
                                    NamedAccent::Violet,
                                    app,
                                    palette,
                                    cx,
                                )),
                        ),
                ),
            palette,
        ))
}

fn accent_circle(
    id: &'static str,
    accent: NamedAccent,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let selected = matches!(&app.prefs.accent, AccentColor::Named(current) if *current == accent);
    let swatch = AccentColor::Named(accent).rgb();
    let ring_color = if selected { swatch } else { palette.surface };
    div()
        .id(id)
        .w(px(26.0))
        .h(px(26.0))
        .rounded(px(999.0))
        .border_2()
        .border_color(rgb(ring_color))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |style| {
            if selected {
                style
            } else {
                style.border_color(rgb(palette.border))
            }
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_named_accent(accent, cx)))
        .child(
            div()
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(999.0))
                .bg(rgb(swatch)),
        )
        .into_any_element()
}
