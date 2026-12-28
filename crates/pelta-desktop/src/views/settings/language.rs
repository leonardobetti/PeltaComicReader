//! Language Settings section.

use gpui::{
    deferred, div, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use super::{field_label, horizontal_row, section_group, section_intro, ChipState};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::prefs::Language;
use crate::theme::ThemePalette;

/// Render Language settings.
pub(super) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let open = app.language_dropdown_open;
    let border = if open { palette.accent } else { palette.border };
    let chevron = if open {
        IconName::ChevronUp
    } else {
        IconName::ChevronDown
    };
    let mut menu = div()
        .id("settings-language-menu")
        .occlude()
        .absolute()
        .top(px(38.0))
        .right(px(0.0))
        .w(px(200.0))
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .rounded(px(6.0))
        .bg(rgb(palette.surface_elevated))
        .border_1()
        .border_color(rgb(palette.border))
        .shadow_lg()
        .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        );
    for (idx, &target) in Language::ALL.iter().enumerate() {
        menu = menu.child(dropdown_option(
            SharedString::from(format!("settings-lang-{idx}")),
            target,
            target.native_label(),
            if lang == target {
                ChipState::Active
            } else {
                ChipState::Idle
            },
            palette,
            cx,
        ));
    }

    div()
        .id("settings-language-section")
        .flex()
        .flex_col()
        .gap(px(16.0))
        .on_click(cx.listener(|this, _, _, cx| this.close_language_dropdown(cx)))
        .child(section_intro(
            t(lang, Key::SettingsLanguage),
            t(lang, Key::SettingsLanguageBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsLanguage),
            div()
                .flex()
                .flex_col()
                .rounded(px(8.0))
                .bg(rgb(palette.surface))
                .border_1()
                .border_color(rgb(palette.border))
                .child(
                    horizontal_row()
                    .child(field_label(t(lang, Key::SettingsInterfaceLanguage), palette))
                    .child(
                        div()
                            .relative()
                            .w(px(200.0))
                            .child(
                                div()
                                    .id("settings-language-dropdown")
                                    .w(px(200.0))
                                    .h(px(34.0))
                                    .px(px(12.0))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(palette.surface_elevated))
                                    .border_1()
                                    .border_color(rgb(border))
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(palette.text))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(palette.sidebar_hover()))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.toggle_language_dropdown(cx);
                                    }))
                                    .child(div().truncate().child(lang.native_label()))
                                    .child(icon(chevron, 14.0, palette.text_muted)),
                            )
                            .when(open, |el| el.child(deferred(menu).with_priority(1))),
                    ),
            ),
            palette,
        ))
}

fn dropdown_option(
    id: SharedString,
    target: Language,
    label: &'static str,
    state: ChipState,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let selected = state == ChipState::Active;
    div()
        .id(id)
        .h(px(34.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .rounded(px(4.0))
        .when(selected, |el| {
            el.bg(rgb(palette.sidebar_active))
                .font_weight(FontWeight::MEDIUM)
        })
        .text_sm()
        .text_color(rgb(palette.text))
        .cursor_pointer()
        .hover(move |style| {
            if selected {
                style
            } else {
                style.bg(palette.sidebar_hover())
            }
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_language(target, cx)))
        .child(div().truncate().child(label))
        .when(selected, |el| {
            el.child(icon(IconName::Check, 14.0, palette.accent_text))
        })
}
