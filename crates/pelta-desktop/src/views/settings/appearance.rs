//! Appearance Settings section.

use gpui::{
    div, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
};

use super::{
    field_label, grouped_card, horizontal_row, row_divider, section_group, section_intro,
    segment_item, segmented_control, ChipState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::{AccentColor, NamedAccent, PalettePreset, ThemeMode};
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
                )
                .child(row_divider(palette))
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsLightPalettes), palette))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(light_preset_pill(
                                    "settings-preset-paper",
                                    PalettePreset::Paper,
                                    t(lang, Key::SettingsPalettePaper),
                                    0x00f6_f5f2,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(light_preset_pill(
                                    "settings-preset-warm",
                                    PalettePreset::Warm,
                                    t(lang, Key::SettingsPaletteWarm),
                                    0x00f6_efe4,
                                    app,
                                    palette,
                                    cx,
                                )),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsDarkPalettes), palette))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(dark_preset_pill(
                                    "settings-preset-night",
                                    PalettePreset::Night,
                                    t(lang, Key::SettingsPaletteNight),
                                    0x0012_141a,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(dark_preset_pill(
                                    "settings-preset-oled",
                                    PalettePreset::Oled,
                                    t(lang, Key::SettingsPaletteOled),
                                    0x0000_0000,
                                    app,
                                    palette,
                                    cx,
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

fn light_preset_pill(
    id: &'static str,
    preset: PalettePreset,
    label: &'static str,
    swatch: u32,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    preset_pill(
        id,
        label,
        swatch,
        if app.prefs.light_preset == preset {
            ChipState::Active
        } else {
            ChipState::Idle
        },
        palette,
        cx.listener(move |this, _, _, cx| this.set_light_preset(preset, cx)),
    )
    .into_any_element()
}

fn dark_preset_pill(
    id: &'static str,
    preset: PalettePreset,
    label: &'static str,
    swatch: u32,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    preset_pill(
        id,
        label,
        swatch,
        if app.prefs.dark_preset == preset {
            ChipState::Active
        } else {
            ChipState::Idle
        },
        palette,
        cx.listener(move |this, _, _, cx| this.set_dark_preset(preset, cx)),
    )
    .into_any_element()
}

fn preset_pill(
    id: &'static str,
    label: &'static str,
    swatch: u32,
    state: ChipState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let border = match state {
        ChipState::Active => palette.accent,
        ChipState::Idle => palette.border,
    };
    div()
        .id(id)
        .h(px(32.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(5.0))
        .bg(rgb(palette.surface_elevated))
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette.text))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .hover(move |style| style.bg(palette.sidebar_hover()))
        .on_click(on_click)
        .child(
            div()
                .w(px(12.0))
                .h(px(12.0))
                .rounded(px(3.0))
                .bg(rgb(swatch))
                .border_1()
                .border_color(rgb(palette.border)),
        )
        .child(label)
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
