//! BoltTorrent-inspired two-column Settings screen.

mod appearance;
mod general;
mod image;
mod reading;
mod updates;

use gpui::{
    div, prelude::*, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::nav::SettingsSection;
use crate::theme::ThemePalette;

/// Whether a settings chip is the current choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChipState {
    /// Selected chip.
    Active,
    /// Unselected chip.
    Idle,
}

/// Primary or secondary settings action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ActionKind {
    /// Accent fill.
    Primary,
    /// Quiet surface fill.
    Secondary,
}

/// Render the Settings route for `section`.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    section: SettingsSection,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let gap = app.prefs.density.gap_px();
    div()
        .id("settings-root")
        .size_full()
        .flex()
        .bg(rgb(palette.bg))
        .text_color(rgb(palette.text))
        .child(category_rail(app, palette, section, cx))
        .child(
            div()
                .id("settings-pane")
                .flex_1()
                .h_full()
                .overflow_y_scroll()
                .px(px(28.0))
                .py(px(24.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(gap + 8.0))
                        .child(pane_header(lang, palette))
                        .when_some(app.settings_toast.clone(), |el, toast| {
                            el.child(toast_banner(toast, palette))
                        })
                        .child(section_body(app, palette, section, cx)),
                ),
        )
}

fn pane_header(lang: crate::prefs::Language, palette: ThemePalette) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::SettingsTitle)),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SettingsSubtitle)),
        )
}

fn toast_banner(toast: String, palette: ThemePalette) -> impl IntoElement {
    div()
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .text_sm()
        .child(toast)
}

fn category_rail(
    app: &PeltaApp,
    palette: ThemePalette,
    section: SettingsSection,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let mut rail = div()
        .id("settings-rail")
        .w(px(220.0))
        .h_full()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(px(12.0))
        .py(px(20.0))
        .bg(rgb(palette.sidebar_bg))
        .border_r_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .px(px(8.0))
                .pb(px(12.0))
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SettingsTitle)),
        );
    for (id, key, target) in [
        (
            "settings-nav-general",
            Key::SettingsGeneral,
            SettingsSection::General,
        ),
        (
            "settings-nav-reading",
            Key::SettingsReading,
            SettingsSection::Reading,
        ),
        (
            "settings-nav-image",
            Key::SettingsImage,
            SettingsSection::Image,
        ),
        (
            "settings-nav-appearance",
            Key::SettingsAppearance,
            SettingsSection::Appearance,
        ),
        (
            "settings-nav-updates",
            Key::SettingsUpdates,
            SettingsSection::Updates,
        ),
    ] {
        rail = rail.child(rail_item(
            id,
            t(lang, key),
            if section == target {
                ChipState::Active
            } else {
                ChipState::Idle
            },
            palette,
            cx.listener(move |this, _, _, cx| this.show_settings(target, cx)),
        ));
    }
    rail
}

fn rail_item(
    id: &'static str,
    label: &'static str,
    state: ChipState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg) = match state {
        ChipState::Active => (palette.surface, palette.text),
        ChipState::Idle => (palette.sidebar_bg, palette.text),
    };
    div()
        .id(id)
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn section_body(
    app: &PeltaApp,
    palette: ThemePalette,
    section: SettingsSection,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    match section {
        SettingsSection::General => general::render(app, palette, cx).into_any_element(),
        SettingsSection::Reading => reading::render(app, palette, cx).into_any_element(),
        SettingsSection::Image => image::render(app, palette, cx).into_any_element(),
        SettingsSection::Appearance => appearance::render(app, palette, cx).into_any_element(),
        SettingsSection::Updates => updates::render(app, palette, cx).into_any_element(),
    }
}

/// Section title plus muted description.
pub(super) fn section_intro(
    title: &'static str,
    body: &'static str,
    palette: ThemePalette,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(body),
        )
}

/// Label above a control group.
pub(super) fn field_label(label: &'static str, palette: ThemePalette) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(palette.text))
        .child(label)
}

/// Horizontal wrap of choice chips.
pub(super) fn chip_row() -> gpui::Div {
    div().flex().flex_wrap().gap(px(8.0))
}

/// One selectable chip.
pub(super) fn chip(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    state: ChipState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match state {
        ChipState::Active => (palette.accent, palette.accent_fg, palette.accent),
        ChipState::Idle => (palette.surface, palette.text, palette.border),
    };
    div()
        .id(id.into())
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .on_click(on_click)
        .child(label.into())
}

/// Primary or secondary action button.
pub(super) fn action_button(
    id: &'static str,
    label: impl Into<SharedString>,
    kind: ActionKind,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match kind {
        ActionKind::Primary => (palette.accent, palette.accent_fg, palette.accent),
        ActionKind::Secondary => (palette.surface, palette.text, palette.border),
    };
    div()
        .id(id)
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .on_click(on_click)
        .child(label.into())
}

/// Card wrapping one settings group.
pub(super) fn card(palette: ThemePalette) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .p(px(16.0))
        .rounded(px(12.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
}
