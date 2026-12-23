//! Appearance Settings section.

use gpui::{
    div, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
};

use super::{
    card_row, chip, chip_row, field_label, grouped_card, row_divider, section_group, section_intro,
    ChipState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::{AccentColor, Density, NamedAccent, PalettePreset, ThemeMode};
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
                    card_row()
                        .child(field_label(t(lang, Key::SettingsThemeMode), palette))
                        .child(
                            chip_row()
                                .child(theme_chip(
                                    "settings-theme-light",
                                    ThemeMode::Light,
                                    t(lang, Key::SettingsThemeLight),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(theme_chip(
                                    "settings-theme-dark",
                                    ThemeMode::Dark,
                                    t(lang, Key::SettingsThemeDark),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(theme_chip(
                                    "settings-theme-system",
                                    ThemeMode::System,
                                    t(lang, Key::SettingsThemeSystem),
                                    app,
                                    palette,
                                    cx,
                                )),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    card_row()
                        .child(field_label(t(lang, Key::SettingsLightPalettes), palette))
                        .child(
                            chip_row()
                                .child(light_preset_chip(
                                    "settings-preset-paper",
                                    PalettePreset::Paper,
                                    t(lang, Key::SettingsPalettePaper),
                                    0x00f6_f5f2,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(light_preset_chip(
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
                    card_row()
                        .child(field_label(t(lang, Key::SettingsDarkPalettes), palette))
                        .child(
                            chip_row()
                                .child(dark_preset_chip(
                                    "settings-preset-night",
                                    PalettePreset::Night,
                                    t(lang, Key::SettingsPaletteNight),
                                    0x0012_141a,
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(dark_preset_chip(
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
                    card_row()
                        .child(field_label(t(lang, Key::SettingsAccent), palette))
                        .child(
                            chip_row()
                                .child(accent_chip(
                                    "settings-accent-cobalt",
                                    NamedAccent::Cobalt,
                                    t(lang, Key::SettingsAccentCobalt),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_chip(
                                    "settings-accent-coral",
                                    NamedAccent::Coral,
                                    t(lang, Key::SettingsAccentCoral),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_chip(
                                    "settings-accent-emerald",
                                    NamedAccent::Emerald,
                                    t(lang, Key::SettingsAccentEmerald),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_chip(
                                    "settings-accent-amber",
                                    NamedAccent::Amber,
                                    t(lang, Key::SettingsAccentAmber),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(accent_chip(
                                    "settings-accent-violet",
                                    NamedAccent::Violet,
                                    t(lang, Key::SettingsAccentViolet),
                                    app,
                                    palette,
                                    cx,
                                )),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    card_row()
                        .child(field_label(t(lang, Key::SettingsDensity), palette))
                        .child(
                            chip_row()
                                .child(density_chip(
                                    "settings-density-compact",
                                    Density::Compact,
                                    t(lang, Key::SettingsDensityCompact),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(density_chip(
                                    "settings-density-normal",
                                    Density::Normal,
                                    t(lang, Key::SettingsDensityNormal),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(density_chip(
                                    "settings-density-comfortable",
                                    Density::Comfortable,
                                    t(lang, Key::SettingsDensityComfortable),
                                    app,
                                    palette,
                                    cx,
                                )),
                        ),
                ),
            palette,
        ))
}

fn theme_chip(
    id: &'static str,
    mode: ThemeMode,
    label: &'static str,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    chip(
        id,
        label,
        if app.prefs.theme_mode == mode {
            ChipState::Active
        } else {
            ChipState::Idle
        },
        palette,
        cx.listener(move |this, _, _, cx| this.set_theme_mode(mode, cx)),
    )
    .into_any_element()
}

fn light_preset_chip(
    id: &'static str,
    preset: PalettePreset,
    label: &'static str,
    swatch: u32,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    preset_chip(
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

fn dark_preset_chip(
    id: &'static str,
    preset: PalettePreset,
    label: &'static str,
    swatch: u32,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    preset_chip(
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

fn preset_chip(
    id: &'static str,
    label: &'static str,
    swatch: u32,
    state: ChipState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match state {
        ChipState::Active => (palette.accent, palette.accent_fg, palette.accent),
        ChipState::Idle => (palette.surface_elevated, palette.text, palette.border),
    };
    div()
        .id(id)
        .min_h(px(36.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .hover(|style| {
            if state == ChipState::Idle {
                style.bg(rgb(palette.surface_hover))
            } else {
                style.bg(rgb(palette.accent_hover))
            }
        })
        .active(|style| {
            if state == ChipState::Idle {
                style.bg(rgb(palette.surface))
            } else {
                style.bg(rgb(palette.accent))
            }
        })
        .on_click(on_click)
        .child(
            div()
                .w(px(14.0))
                .h(px(14.0))
                .rounded(px(4.0))
                .bg(rgb(swatch))
                .border_1()
                .border_color(rgb(palette.border)),
        )
        .child(label)
}

fn accent_chip(
    id: &'static str,
    accent: NamedAccent,
    label: &'static str,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let selected = matches!(&app.prefs.accent, AccentColor::Named(current) if *current == accent);
    let swatch = AccentColor::Named(accent).rgb();
    preset_chip(
        id,
        label,
        swatch,
        if selected {
            ChipState::Active
        } else {
            ChipState::Idle
        },
        palette,
        cx.listener(move |this, _, _, cx| this.set_named_accent(accent, cx)),
    )
    .into_any_element()
}

fn density_chip(
    id: &'static str,
    density: Density,
    label: &'static str,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    chip(
        id,
        label,
        if app.prefs.density == density {
            ChipState::Active
        } else {
            ChipState::Idle
        },
        palette,
        cx.listener(move |this, _, _, cx| this.set_density(density, cx)),
    )
    .into_any_element()
}
