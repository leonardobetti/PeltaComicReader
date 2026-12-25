//! Keyboard shortcuts settings section: view and rebind shortcuts live.

use gpui::{
    div, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled,
};

use super::{ghost_button, grouped_card, horizontal_row, row_divider, section_group, section_intro};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::{Keybindings, ShortcutAction};
use crate::theme::ThemePalette;

/// General application shortcuts.
const GENERAL_SHORTCUTS: &[(ShortcutAction, Key)] = &[
    (ShortcutAction::Quit, Key::ShortcutQuit),
    (ShortcutAction::OpenSettings, Key::ShortcutOpenSettings),
    (ShortcutAction::SearchLibrary, Key::ShortcutSearchLibrary),
];

/// Immersive reader shortcuts.
const READER_SHORTCUTS: &[(ShortcutAction, Key)] = &[
    (ShortcutAction::NextPage, Key::ShortcutNextPage),
    (ShortcutAction::PrevPage, Key::ShortcutPrevPage),
    (ShortcutAction::FirstPage, Key::ShortcutFirstPage),
    (ShortcutAction::LastPage, Key::ShortcutLastPage),
    (
        ShortcutAction::ToggleFullscreen,
        Key::ShortcutToggleFullscreen,
    ),
    (ShortcutAction::ToggleHud, Key::ShortcutToggleHud),
    (ShortcutAction::ZoomIn, Key::ShortcutZoomIn),
    (ShortcutAction::ZoomOut, Key::ShortcutZoomOut),
    (ShortcutAction::ZoomReset, Key::ShortcutZoomReset),
    (ShortcutAction::CloseReader, Key::ShortcutCloseReader),
];

/// Render the Keyboard shortcuts settings section.
pub(super) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(section_intro(
            t(lang, Key::SettingsKeyboard),
            t(lang, Key::SettingsKeyboardBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupGeneral),
            shortcut_card(app, GENERAL_SHORTCUTS, palette, cx),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsReading),
            shortcut_card(app, READER_SHORTCUTS, palette, cx),
            palette,
        ))
        .child(ghost_button(
            "settings-keyboard-reset",
            t(lang, Key::SettingsKeyboardReset),
            palette,
            cx.listener(|this, _, _, cx| this.reset_keybindings(cx)),
        ))
}

fn shortcut_card(
    app: &PeltaApp,
    items: &[(ShortcutAction, Key)],
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> gpui::Div {
    let lang = app.prefs.language;
    let mut card = grouped_card(palette);
    for (idx, &(action, label_key)) in items.iter().enumerate() {
        if idx > 0 {
            card = card.child(row_divider(palette));
        }
        let recording = app.recording_shortcut == Some(action);
        let keycap_text = if recording {
            t(lang, Key::SettingsKeyboardPressPrompt).to_owned()
        } else {
            Keybindings::display(app.prefs.keybindings.get(action))
        };
        let border_color = if recording {
            palette.accent
        } else {
            palette.border
        };
        let text_color = if recording {
            palette.accent
        } else {
            palette.text
        };
        card = card.child(
            horizontal_row()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(palette.text))
                        .child(t(lang, label_key)),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("shortcut-{action:?}")))
                        .min_w(px(72.0))
                        .h(px(30.0))
                        .px(px(10.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(5.0))
                        .bg(rgb(palette.surface_elevated))
                        .border_1()
                        .border_color(rgb(border_color))
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(text_color))
                        .cursor_pointer()
                        .hover(move |style| {
                            if recording {
                                style
                            } else {
                                style.bg(palette.sidebar_hover())
                            }
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.toggle_recording_shortcut(action, window, cx);
                        }))
                        .child(keycap_text),
                ),
        );
    }
    card
}
