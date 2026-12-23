//! Linear / BoltTorrent single-sidebar Settings screen.

mod appearance;
mod general;
mod image;
mod reading;
mod updates;

use gpui::{
    div, prelude::*, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::nav::SettingsSection;
use crate::theme::ThemePalette;
use crate::updates::UpdateStatus;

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
    div()
        .id("settings-root")
        .size_full()
        .flex()
        .bg(rgb(palette.bg))
        .text_color(rgb(palette.text))
        .track_focus(&app.settings_focus_handle(cx))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            if event.keystroke.key.as_str() == "escape" {
                this.show_library(cx);
            }
        }))
        .child(category_rail(app, palette, section, cx))
        .child(
            div()
                .id("settings-pane")
                .flex_1()
                .h_full()
                .overflow_y_scroll()
                .px(px(36.0))
                .py(px(28.0))
                .child(
                    div()
                        .w_full()
                        .max_w(px(680.0))
                        .flex()
                        .flex_col()
                        .gap(px(20.0))
                        .when_some(app.settings_toast.clone(), |el, toast| {
                            el.child(toast_banner(toast, palette, cx))
                        })
                        .child(section_body(app, palette, section, cx)),
                ),
        )
}

fn toast_banner(
    toast: String,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .text_sm()
        .child(div().flex_1().min_w_0().child(toast))
        .child(
            div()
                .id("settings-toast-dismiss")
                .w(px(32.0))
                .h(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .on_click(cx.listener(|this, _, _, cx| this.dismiss_settings_toast(cx)))
                .child(icon(IconName::X, 14.0, palette.text_muted)),
        )
}

fn category_rail(
    app: &PeltaApp,
    palette: ThemePalette,
    section: SettingsSection,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let update_ready = matches!(app.update_status, UpdateStatus::Available { .. });
    let mut rail = div()
        .id("settings-rail")
        .w(px(232.0))
        .h_full()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .px(px(12.0))
        .py(px(16.0))
        .bg(rgb(palette.sidebar_bg))
        .border_r_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .id("settings-back")
                .min_h(px(40.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(palette.surface_hover)))
                .on_click(cx.listener(|this, _, _, cx| this.show_library(cx)))
                .child(icon(IconName::ArrowLeft, 16.0, palette.text))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(t(lang, Key::SettingsBackToLibrary)),
                ),
        )
        .child(
            div()
                .h(px(1.0))
                .w_full()
                .bg(rgb(palette.border))
                .my(px(8.0)),
        )
        .child(
            div()
                .px(px(10.0))
                .pb(px(8.0))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SettingsTitle)),
        );
    for (id, key, target, glyph) in [
        (
            "settings-nav-general",
            Key::SettingsGeneralTitle,
            SettingsSection::General,
            IconName::Folder,
        ),
        (
            "settings-nav-reading",
            Key::SettingsReading,
            SettingsSection::Reading,
            IconName::BookOpen,
        ),
        (
            "settings-nav-image",
            Key::SettingsImage,
            SettingsSection::Image,
            IconName::Image,
        ),
        (
            "settings-nav-appearance",
            Key::SettingsAppearance,
            SettingsSection::Appearance,
            IconName::Palette,
        ),
        (
            "settings-nav-updates",
            Key::SettingsUpdatesTitle,
            SettingsSection::Updates,
            IconName::RefreshCw,
        ),
    ] {
        rail = rail.child(rail_item(
            id,
            t(lang, key),
            glyph,
            if section == target {
                ChipState::Active
            } else {
                ChipState::Idle
            },
            if update_ready && target == SettingsSection::Updates {
                UpdateBadge::Visible
            } else {
                UpdateBadge::Hidden
            },
            palette,
            cx.listener(move |this, _, _, cx| this.show_settings(target, cx)),
        ));
    }
    rail
}

/// Whether the Updates nav item shows the available-update dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpdateBadge {
    /// Show the accent dot.
    Visible,
    /// Hide the accent dot.
    Hidden,
}

fn rail_item(
    id: &'static str,
    label: &'static str,
    glyph: IconName,
    state: ChipState,
    update_dot: UpdateBadge,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match state {
        ChipState::Active => (palette.surface, palette.text, palette.border),
        ChipState::Idle => (palette.sidebar_bg, palette.text, palette.sidebar_bg),
    };
    let mut row = div()
        .id(id)
        .min_h(px(40.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .on_click(on_click)
        .child(icon(glyph, 16.0, fg))
        .child(div().flex_1().min_w_0().truncate().child(label));
    if update_dot == UpdateBadge::Visible {
        row = row.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .rounded(px(999.0))
                .bg(rgb(palette.accent)),
        );
    }
    row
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
        .min_h(px(36.0))
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(rgb(bg))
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
        .self_start()
        .min_h(px(40.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .hover(|style| {
            if kind == ActionKind::Primary {
                style.bg(rgb(palette.accent_hover))
            } else {
                style.bg(rgb(palette.surface_hover))
            }
        })
        .on_click(on_click)
        .child(label.into())
}

/// On/off state for a settings toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ToggleState {
    /// Setting is enabled.
    On,
    /// Setting is disabled.
    Off,
}

/// Linear-style boolean row with a pill toggle.
pub(super) fn toggle_row(
    id: &'static str,
    label: &'static str,
    caption: &'static str,
    state: ToggleState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let on = state == ToggleState::On;
    let track = if on {
        palette.accent
    } else {
        palette.progress_track
    };
    let knob_left = if on { 18.0 } else { 2.0 };
    div()
        .id(id)
        .min_h(px(44.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(div().font_weight(FontWeight::MEDIUM).child(label))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(caption),
                ),
        )
        .child(
            div()
                .relative()
                .w(px(36.0))
                .h(px(20.0))
                .rounded(px(999.0))
                .bg(rgb(track))
                .child(
                    div()
                        .absolute()
                        .top(px(2.0))
                        .left(px(knob_left))
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(px(999.0))
                        .bg(rgb(palette.surface_elevated)),
                ),
        )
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
