//! Appearance Settings section.

use gpui::{
    div, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use super::{
    field_label, grouped_card, horizontal_row, section_group, section_intro, ChipState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::prefs::{AccentColor, NamedAccent, ThemeMode};
use crate::theme::{preview_palette, ThemePalette};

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
            grouped_card(palette).child(
                div()
                    .px(px(20.0))
                    .py(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(field_label(t(lang, Key::SettingsThemeMode), palette))
                    .child(
                        div()
                            .flex()
                            .gap(px(14.0))
                            .child(theme_preview_card(
                                "settings-theme-light",
                                t(lang, Key::SettingsThemeLight),
                                IconName::Sun,
                                ThemeMode::Light,
                                app,
                                palette,
                                cx,
                            ))
                            .child(theme_preview_card(
                                "settings-theme-dark",
                                t(lang, Key::SettingsThemeDark),
                                IconName::Moon,
                                ThemeMode::Dark,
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
            grouped_card(palette).child(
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

fn theme_preview_card(
    id: &'static str,
    label: &'static str,
    glyph: IconName,
    mode: ThemeMode,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let selected = app.prefs.theme_mode == mode;
    let state = if selected {
        ChipState::Active
    } else {
        ChipState::Idle
    };
    let preview = preview_palette(&app.prefs, mode);
    let border = if selected {
        palette.accent
    } else {
        palette.border
    };
    let card_bg = if selected {
        palette.surface_elevated
    } else {
        palette.bg
    };
    let icon_color = if selected {
        palette.accent_text
    } else {
        palette.text_muted
    };

    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(10.0))
        .bg(rgb(card_bg))
        .border_2()
        .border_color(rgb(border))
        .overflow_hidden()
        .cursor_pointer()
        .hover(move |style| {
            if selected {
                style
            } else {
                style
                    .border_color(rgb(palette.text_muted))
                    .bg(rgb(palette.surface_hover))
            }
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.set_theme_mode(mode, cx);
        }))
        .child(theme_preview_canvas(preview))
        .child(theme_card_footer(label, glyph, icon_color, state, palette))
        .into_any_element()
}

fn theme_preview_canvas(preview: ThemePalette) -> impl IntoElement {
    div()
        .w_full()
        .h(px(138.0))
        .p(px(10.0))
        .bg(rgb(preview.sidebar_bg))
        .child(
            div()
                .size_full()
                .flex()
                .rounded(px(7.0))
                .bg(rgb(preview.bg))
                .border_1()
                .border_color(rgb(preview.border))
                .overflow_hidden()
                .child(preview_sidebar(preview))
                .child(preview_library(preview)),
        )
}

fn preview_sidebar(preview: ThemePalette) -> impl IntoElement {
    div()
        .w(px(62.0))
        .h_full()
        .p(px(7.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .bg(rgb(preview.sidebar_bg))
        .border_r_1()
        .border_color(rgb(preview.border))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(3.0))
                .pb(px(2.0))
                .child(window_dot(preview.border))
                .child(window_dot(preview.border))
                .child(window_dot(preview.border)),
        )
        .child(
            div()
                .h(px(13.0))
                .px(px(5.0))
                .rounded(px(3.5))
                .bg(rgb(preview.sidebar_active))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .w(px(5.0))
                        .h(px(5.0))
                        .rounded(px(1.5))
                        .bg(rgb(preview.accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(3.5))
                        .rounded(px(2.0))
                        .bg(rgb(preview.text)),
                ),
        )
        .child(preview_nav_row(preview, 0.85))
        .child(preview_nav_row(preview, 0.65))
}

fn window_dot(color: u32) -> impl IntoElement {
    div()
        .w(px(4.5))
        .h(px(4.5))
        .rounded(px(999.0))
        .bg(rgb(color))
}

fn preview_nav_row(preview: ThemePalette, width_ratio: f32) -> impl IntoElement {
    let bar_width = 28.0 * width_ratio;
    div()
        .h(px(10.0))
        .px(px(5.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .w(px(4.5))
                .h(px(4.5))
                .rounded(px(1.5))
                .bg(rgb(preview.border)),
        )
        .child(
            div()
                .w(px(bar_width))
                .h(px(3.0))
                .rounded(px(2.0))
                .bg(rgb(preview.border)),
        )
}

fn preview_library(preview: ThemePalette) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .p(px(9.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .bg(rgb(preview.bg))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(52.0))
                        .h(px(5.5))
                        .rounded(px(3.0))
                        .bg(rgb(preview.text)),
                )
                .child(
                    div()
                        .w(px(26.0))
                        .h(px(10.0))
                        .rounded(px(3.0))
                        .bg(rgb(preview.accent)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .gap(px(6.0))
                .child(preview_comic_card(preview, Some(0.75)))
                .child(preview_comic_card(preview, Some(0.35)))
                .child(preview_comic_card(preview, None)),
        )
}

fn preview_comic_card(preview: ThemePalette, progress: Option<f32>) -> impl IntoElement {
    let track = div()
        .w_full()
        .h(px(2.5))
        .rounded(px(999.0))
        .bg(rgb(preview.progress_track))
        .overflow_hidden();

    let track = if let Some(fraction) = progress {
        track.child(
            div()
                .w(gpui::relative(fraction))
                .h_full()
                .rounded(px(999.0))
                .bg(rgb(preview.progress_fill)),
        )
    } else {
        track
    };

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .p(px(4.0))
        .rounded(px(4.0))
        .bg(rgb(preview.surface_elevated))
        .border_1()
        .border_color(rgb(preview.border))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex_1()
                .w_full()
                .rounded(px(2.5))
                .bg(rgb(preview.surface_hover)),
        )
        .child(
            div()
                .w(px(28.0))
                .h(px(3.0))
                .rounded(px(2.0))
                .bg(rgb(preview.text_muted)),
        )
        .child(track)
}

fn theme_card_footer(
    label: &'static str,
    glyph: IconName,
    icon_color: u32,
    state: ChipState,
    palette: ThemePalette,
) -> impl IntoElement {
    let selected = state == ChipState::Active;
    let badge = if selected {
        div()
            .w(px(18.0))
            .h(px(18.0))
            .rounded(px(999.0))
            .bg(rgb(palette.accent))
            .flex()
            .items_center()
            .justify_center()
            .child(icon(IconName::Check, 11.0, palette.accent_fg))
    } else {
        div()
            .w(px(18.0))
            .h(px(18.0))
            .rounded(px(999.0))
            .border_1()
            .border_color(rgb(palette.border))
    };

    div()
        .px(px(12.0))
        .py(px(10.0))
        .border_t_1()
        .border_color(rgb(palette.border_subtle))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon(glyph, 14.0, icon_color))
                .child(
                    div()
                        .text_sm()
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(rgb(palette.text))
                        .child(label),
                ),
        )
        .child(badge)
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
