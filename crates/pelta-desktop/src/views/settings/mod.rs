//! Linear / BoltTorrent single-sidebar Settings screen.

mod appearance;
mod general;
mod image;
mod keyboard;
mod language;
mod reading;
mod updates;

use gpui::{
    div, prelude::*, px, rgb, rgba, AnyElement, Context, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::nav::SettingsSection;
use crate::theme::ThemePalette;
use crate::updates::UpdateStatus;
use crate::views::sidebar::SIDEBAR_WIDTH;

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
            if this.recording_shortcut.is_some() {
                this.capture_shortcut(event, cx);
                return;
            }
            if this.handle_global_shortcut(event, cx) {
                return;
            }
            if event.keystroke.key.as_str() == "escape" {
                if this.language_dropdown_open {
                    this.close_language_dropdown(cx);
                } else {
                    this.show_library(cx);
                }
            }
        }))
        .child(category_rail(app, palette, section, cx))
        .child(
            div()
                .id("settings-pane")
                .flex_1()
                .h_full()
                .overflow_y_scroll()
                .px(px(40.0))
                .py(px(32.0))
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
                .hover(move |style| style.bg(palette.sidebar_hover()))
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
        .w(px(SIDEBAR_WIDTH))
        .h_full()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .px(px(12.0))
        .py(px(16.0))
        .bg(rgb(palette.sidebar_bg))
        .border_r_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .id("settings-back")
                .min_h(px(34.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(px(6.0))
                .text_size(px(13.0))
                .font_weight(FontWeight::NORMAL)
                .cursor_pointer()
                .hover(move |style| style.bg(palette.sidebar_hover()))
                .on_click(cx.listener(|this, _, _, cx| this.show_library(cx)))
                .child(icon(IconName::ArrowLeft, 14.0, palette.text))
                .child(t(lang, Key::SettingsBackToLibrary)),
        )
        .child(
            div()
                .h(px(1.0))
                .w_full()
                .bg(rgb(palette.border_subtle))
                .my(px(8.0)),
        )
        .child(
            div()
                .px(px(8.0))
                .pb(px(4.0))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::SettingsTitle).to_uppercase()),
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
            "settings-nav-language",
            Key::SettingsLanguage,
            SettingsSection::Language,
            IconName::Globe,
        ),
        (
            "settings-nav-keyboard",
            Key::SettingsKeyboard,
            SettingsSection::Keyboard,
            IconName::Keyboard,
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
    let bg = match state {
        ChipState::Active => palette.sidebar_active,
        ChipState::Idle => palette.sidebar_bg,
    };
    let mut row = div()
        .id(id)
        .min_h(px(34.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(px(6.0))
        .bg(rgb(bg))
        .text_size(px(13.0))
        .text_color(rgb(palette.text))
        .font_weight(if state == ChipState::Active {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        })
        .cursor_pointer()
        .hover(move |style| {
            if state == ChipState::Idle {
                style.bg(palette.sidebar_hover())
            } else {
                style
            }
        })
        .on_click(on_click)
        .child(icon(glyph, 14.0, palette.text))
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
        SettingsSection::Language => language::render(app, palette, cx).into_any_element(),
        SettingsSection::Keyboard => keyboard::render(app, palette, cx).into_any_element(),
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
        .gap(px(4.0))
        .pb(px(4.0))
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

/// Subtle uppercase tracked heading above a grouped settings card.
pub(super) fn section_group(
    heading: &'static str,
    content: gpui::Div,
    palette: ThemePalette,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .px(px(4.0))
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette.text_muted))
                .child(tracked_uppercase(heading)),
        )
        .child(content)
}

/// Uppercase label with subtle hair-space tracking for Linear-style category headers.
fn tracked_uppercase(label: &str) -> String {
    label.to_uppercase()
}

/// Label above a control group inside a settings row.
pub(super) fn field_label(label: &'static str, palette: ThemePalette) -> impl IntoElement {
    div()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette.text))
        .child(label)
}

/// Horizontal segmented-control track matching Figma `Pelta/SegmentedControl`.
pub(super) fn segmented_control(palette: ThemePalette) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .h(px(34.0))
        .p(px(3.0))
        .gap(px(2.0))
        .rounded(px(7.0))
        .bg(rgb(palette.segment_track))
}

/// One segment inside a [`segmented_control`].
pub(super) fn segment_item(
    id: &'static str,
    label: &'static str,
    state: ChipState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let base = div()
        .id(id)
        .h(px(28.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .rounded(px(5.0))
        .text_size(px(12.5))
        .cursor_pointer()
        .on_click(on_click)
        .child(label);
    match state {
        ChipState::Active => base
            .bg(rgb(palette.surface_elevated))
            .border_1()
            .border_color(rgb(palette.border_subtle))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(palette.text)),
        ChipState::Idle => base
            .text_color(rgb(palette.text_muted))
            .hover(|style| style.text_color(rgb(palette.text))),
    }
}

/// Quiet ghost button with no border or background until hovered.
pub(super) fn ghost_button(
    id: &'static str,
    label: impl Into<SharedString>,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .self_start()
        .h(px(34.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette.text_muted))
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(palette.sidebar_hover())
                .text_color(rgb(palette.text))
        })
        .on_click(on_click)
        .child(label.into())
}

/// Primary or secondary action button matching the Library toolbar standard.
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
        .h(px(34.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .bg(rgb(bg))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .hover(|style| {
            if kind == ActionKind::Primary {
                style.bg(rgb(palette.accent_hover))
            } else {
                style.bg(palette.sidebar_hover())
            }
        })
        .active(|style| {
            if kind == ActionKind::Primary {
                style.bg(rgb(palette.accent))
            } else {
                style.bg(rgb(palette.surface))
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

/// Linear-style boolean row with a crisp rounded pill switch and sliding knob.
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
        palette.toggle_off_track
    };
    let track_border = if on { palette.accent } else { palette.border };
    let knob_left = if on { 20.0 } else { 2.0 };
    div()
        .id(id)
        .min_h(px(56.0))
        .px(px(20.0))
        .py(px(14.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .cursor_pointer()
        .hover(move |style| style.bg(palette.sidebar_hover()))
        .on_click(on_click)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette.text))
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child(caption),
                ),
        )
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .w(px(40.0))
                .h(px(22.0))
                .rounded(px(999.0))
                .bg(rgb(track))
                .border_1()
                .border_color(rgb(track_border))
                .child(
                    div()
                        .absolute()
                        .top(px(2.0))
                        .left(px(knob_left))
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(px(999.0))
                        .bg(rgb(0x00ff_ffff))
                        .border_1()
                        .border_color(rgba(0x0000_0024)),
                ),
        )
}

/// Grouped settings card containing rows separated by [`row_divider`].
pub(super) fn grouped_card(palette: ThemePalette) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(8.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .overflow_hidden()
}

/// Single horizontal label + control row inside a [`grouped_card`].
pub(super) fn horizontal_row() -> gpui::Div {
    div()
        .px(px(20.0))
        .py(px(16.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
}

/// Subtle hairline divider between sibling rows inside a [`grouped_card`].
pub(super) fn row_divider(palette: ThemePalette) -> impl IntoElement {
    div().h(px(1.0)).w_full().bg(rgb(palette.border_subtle))
}
