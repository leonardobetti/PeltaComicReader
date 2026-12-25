//! Modal overlays for New Folder, Move, and Remove to Trash.

use gpui::{
    div, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
};

use super::toolbar::{action_button, text_field, ButtonKind, FieldFocus, TextField, TextTone};
use super::{InputTarget, LibraryDialog};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;

/// Render the active library dialog over a dimmed backdrop.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .id("library-dialog-backdrop")
        .occlude()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::rgba(0x0000_0080))
        .track_focus(&app.dialog_focus(cx))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            this.on_library_key(event, cx);
        }))
        .on_click(cx.listener(|this, _, _, cx| this.cancel_library_dialog(cx)))
        .child(match &app.library_view.dialog {
            LibraryDialog::NewFolder => new_folder_dialog(app, palette, cx),
            LibraryDialog::RenameFolder(_) => rename_folder_dialog(app, palette, cx),
            LibraryDialog::Move(_) => move_dialog(app, palette, cx),
            LibraryDialog::ConfirmTrash(_) => trash_dialog(app, palette, cx),
            LibraryDialog::None => div().into_any_element(),
        })
}

fn panel(palette: ThemePalette, cx: &mut Context<'_, PeltaApp>) -> gpui::Stateful<gpui::Div> {
    div()
        .id("library-dialog-panel")
        .occlude()
        .w(px(420.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .rounded(px(10.0))
        .bg(rgb(palette.surface_elevated))
        .border_1()
        .border_color(rgb(palette.border))
        .shadow_lg()
        .on_click(cx.listener(|_, _, _, cx| {
            cx.stop_propagation();
        }))
}

fn new_folder_dialog(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let lang = app.prefs.language;
    let name = app.library_view.new_folder_name.clone();
    let tone = if name.is_empty() {
        TextTone::Muted
    } else {
        TextTone::Normal
    };
    let display = if name.is_empty() {
        t(lang, Key::LibraryNewFolderPlaceholder).to_owned()
    } else {
        name
    };
    let focus_state = if app.library_view.input_target == InputTarget::NewFolder {
        FieldFocus::Active
    } else {
        FieldFocus::Idle
    };
    panel(palette, cx)
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::LibraryNewFolderTitle)),
        )
        .child(text_field(TextField {
            id: "new-folder-name",
            display,
            tone,
            palette,
            focus: app.dialog_focus(cx),
            focus_state,
            view: cx.entity(),
            on_click: cx.listener(|this, _, window, cx| this.focus_dialog_input(window, cx)),
            on_key: cx.listener(|this, event, _, cx| this.on_library_key(event, cx)),
        }))
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(action_button(
                    "new-folder-cancel",
                    t(lang, Key::LibraryCancel),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.cancel_library_dialog(cx)),
                ))
                .child(action_button(
                    "new-folder-create",
                    t(lang, Key::LibraryCreate),
                    palette,
                    ButtonKind::Primary,
                    cx.listener(|this, _, _, cx| this.confirm_new_folder(cx)),
                )),
        )
        .into_any_element()
}

fn rename_folder_dialog(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let lang = app.prefs.language;
    let LibraryDialog::RenameFolder(dialog) = &app.library_view.dialog else {
        return panel(palette, cx).into_any_element();
    };
    let name = dialog.new_name.clone();
    let tone = if name.is_empty() {
        TextTone::Muted
    } else {
        TextTone::Normal
    };
    let display = if name.is_empty() {
        t(lang, Key::LibraryRenameFolderPlaceholder).to_owned()
    } else {
        name
    };
    let focus_state = if app.library_view.input_target == InputTarget::RenameFolder {
        FieldFocus::Active
    } else {
        FieldFocus::Idle
    };
    panel(palette, cx)
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::LibraryRename)),
        )
        .child(text_field(TextField {
            id: "rename-folder-name",
            display,
            tone,
            palette,
            focus: app.dialog_focus(cx),
            focus_state,
            view: cx.entity(),
            on_click: cx.listener(|this, _, window, cx| this.focus_dialog_input(window, cx)),
            on_key: cx.listener(|this, event, _, cx| this.on_library_key(event, cx)),
        }))
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(action_button(
                    "rename-folder-cancel",
                    t(lang, Key::LibraryCancel),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.cancel_library_dialog(cx)),
                ))
                .child(action_button(
                    "rename-folder-confirm",
                    t(lang, Key::LibraryRename),
                    palette,
                    ButtonKind::Primary,
                    cx.listener(|this, _, _, cx| this.confirm_rename_folder(cx)),
                )),
        )
        .into_any_element()
}

fn move_dialog(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let lang = app.prefs.language;
    let LibraryDialog::Move(dialog) = &app.library_view.dialog else {
        return panel(palette, cx).into_any_element();
    };
    let mut folder_list = div()
        .id("move-folder-list")
        .max_h(px(220.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(4.0));
    for (rel, label) in &app.library_view.move_folders {
        let selected = dialog.new_folder.trim().is_empty() && dialog.dest_rel == *rel;
        let dest = rel.clone();
        folder_list = folder_list.child(
            div()
                .id(SharedString::from(format!("move-dest-{rel}")))
                .min_h(px(36.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .rounded(px(8.0))
                .bg(rgb(if selected {
                    palette.accent
                } else {
                    palette.surface
                }))
                .text_color(rgb(if selected {
                    palette.accent_fg
                } else {
                    palette.text
                }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_move_destination(dest.clone(), cx);
                }))
                .child(label.clone()),
        );
    }
    let typed = dialog.new_folder.clone();
    let tone = if typed.is_empty() {
        TextTone::Muted
    } else {
        TextTone::Normal
    };
    let display = if typed.is_empty() {
        t(lang, Key::LibraryMoveNewFolder).to_owned()
    } else {
        typed
    };
    let focus_state = if app.library_view.input_target == InputTarget::MoveFolder {
        FieldFocus::Active
    } else {
        FieldFocus::Idle
    };
    panel(palette, cx)
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::LibraryMoveTitle)),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(dialog.title.clone()),
        )
        .child(folder_list)
        .child(text_field(TextField {
            id: "move-new-folder",
            display,
            tone,
            palette,
            focus: app.dialog_focus(cx),
            focus_state,
            view: cx.entity(),
            on_click: cx.listener(|this, _, window, cx| this.focus_move_input(window, cx)),
            on_key: cx.listener(|this, event, _, cx| this.on_library_key(event, cx)),
        }))
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(action_button(
                    "move-cancel",
                    t(lang, Key::LibraryCancel),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.cancel_library_dialog(cx)),
                ))
                .child(action_button(
                    "move-confirm",
                    t(lang, Key::LibraryMoveConfirm),
                    palette,
                    ButtonKind::Primary,
                    cx.listener(|this, _, _, cx| this.confirm_move(cx)),
                )),
        )
        .into_any_element()
}

fn trash_dialog(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    let lang = app.prefs.language;
    let LibraryDialog::ConfirmTrash(dialog) = &app.library_view.dialog else {
        return panel(palette, cx).into_any_element();
    };
    panel(palette, cx)
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::LibraryTrashTitle)),
        )
        .child(div().child(dialog.title.clone()))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::LibraryTrashBody)),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.0))
                .child(action_button(
                    "trash-cancel",
                    t(lang, Key::LibraryCancel),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.cancel_library_dialog(cx)),
                ))
                .child(action_button(
                    "trash-confirm",
                    t(lang, Key::LibraryTrashConfirm),
                    palette,
                    ButtonKind::Danger,
                    cx.listener(|this, _, _, cx| this.confirm_trash(cx)),
                )),
        )
        .into_any_element()
}
