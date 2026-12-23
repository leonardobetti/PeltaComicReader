//! Artcraft-style library toolbar: breadcrumbs, search, pills, and actions.

use gpui::ElementInputHandler;
use gpui::{
    canvas, div, px, rgb, AnyElement, Context, Entity, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window,
};

use super::{BrowsePill, InputTarget};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::LibraryLayout;
use crate::theme::ThemePalette;

/// Render the library top bar.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let crumbs = super::breadcrumbs(
        t(lang, Key::SidebarLibrary),
        &app.library_view.folder_rel_path,
    );
    let mut crumb_row = div().flex().flex_wrap().items_center().gap(px(6.0));
    for (index, crumb) in crumbs.into_iter().enumerate() {
        if index > 0 {
            crumb_row = crumb_row.child(div().text_color(rgb(palette.text_muted)).child("/"));
        }
        let rel = crumb.rel_path.clone();
        let is_last = crumb.rel_path == app.library_view.folder_rel_path;
        crumb_row = crumb_row.child(
            div()
                .id(SharedString::from(format!(
                    "crumb-{index}-{}",
                    crumb.rel_path
                )))
                .cursor_pointer()
                .text_color(rgb(if is_last {
                    palette.text
                } else {
                    palette.accent
                }))
                .font_weight(if is_last {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if rel.is_empty() {
                        this.show_library(cx);
                    } else {
                        this.show_folder(rel.clone(), cx);
                    }
                }))
                .child(crumb.label),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .px(px(24.0))
        .pt(px(20.0))
        .pb(px(12.0))
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::LibraryTitle)),
        )
        .child(crumb_row)
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::LibraryPlaceholder)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(search_box(app, palette, cx))
                .child(pill(
                    "pill-recent",
                    t(lang, Key::LibrarySortRecent),
                    if app.library_view.active_pill() == BrowsePill::Recent {
                        PillState::Active
                    } else {
                        PillState::Idle
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.apply_library_pill(BrowsePill::Recent, cx)),
                ))
                .child(pill(
                    "pill-az",
                    t(lang, Key::LibrarySortAz),
                    if app.library_view.active_pill() == BrowsePill::TitleAsc {
                        PillState::Active
                    } else {
                        PillState::Idle
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.apply_library_pill(BrowsePill::TitleAsc, cx)),
                ))
                .child(pill(
                    "pill-progress",
                    t(lang, Key::LibraryFilterInProgress),
                    if app.library_view.active_pill() == BrowsePill::InProgress {
                        PillState::Active
                    } else {
                        PillState::Idle
                    },
                    palette,
                    cx.listener(|this, _, _, cx| {
                        this.apply_library_pill(BrowsePill::InProgress, cx);
                    }),
                ))
                .child(pill(
                    "pill-unread",
                    t(lang, Key::LibraryFilterUnread),
                    if app.library_view.active_pill() == BrowsePill::Unread {
                        PillState::Active
                    } else {
                        PillState::Idle
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.apply_library_pill(BrowsePill::Unread, cx)),
                ))
                .child(layout_toggle(app, palette, cx))
                .child(div().flex_1())
                .child(action_button(
                    "tb-add",
                    t(lang, Key::LibraryAddComics),
                    palette,
                    ButtonKind::Primary,
                    cx.listener(|this, _, _, cx| this.add_comics(cx)),
                ))
                .child(action_button(
                    "tb-new-folder",
                    t(lang, Key::LibraryNewFolder),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, window, cx| this.open_new_folder_dialog(window, cx)),
                ))
                .child(action_button(
                    "tb-rescan",
                    t(lang, Key::LibraryRescan),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.rescan_library(cx)),
                ))
                .child(action_button(
                    "tb-open",
                    t(lang, Key::LibraryOpenFile),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.open_file(cx)),
                )),
        )
}

/// Visual weight of an action button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonKind {
    /// Accent fill.
    Primary,
    /// Quiet surface fill.
    Secondary,
}

/// Whether a pill is the current choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PillState {
    /// Selected pill.
    Active,
    /// Unselected pill.
    Idle,
}

/// Placeholder versus typed text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextTone {
    /// Showing placeholder copy.
    Muted,
    /// Showing user text.
    Normal,
}

/// Whether a text field currently owns input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldFocus {
    /// Field is focused.
    Active,
    /// Field is idle.
    Idle,
}

/// Primary or secondary action button used by the toolbar and empty state.
pub(crate) fn action_button(
    id: &'static str,
    label: &'static str,
    palette: ThemePalette,
    kind: ButtonKind,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match kind {
        ButtonKind::Primary => (palette.accent, palette.accent_fg, palette.accent),
        ButtonKind::Secondary => (palette.surface, palette.text, palette.border),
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
        .child(label)
}

fn pill(
    id: &'static str,
    label: &'static str,
    state: PillState,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match state {
        PillState::Active => (palette.accent, palette.accent_fg, palette.accent),
        PillState::Idle => (palette.surface, palette.text, palette.border),
    };
    div()
        .id(id)
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(999.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .text_sm()
        .on_click(on_click)
        .child(label)
}

fn layout_toggle(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    div()
        .flex()
        .gap(px(4.0))
        .child(pill(
            "layout-grid",
            t(lang, Key::OnboardingLayoutGrid),
            if app.prefs.library_layout == LibraryLayout::Grid {
                PillState::Active
            } else {
                PillState::Idle
            },
            palette,
            cx.listener(|this, _, _, cx| this.persist_library_layout(LibraryLayout::Grid, cx)),
        ))
        .child(pill(
            "layout-list",
            t(lang, Key::OnboardingLayoutList),
            if app.prefs.library_layout == LibraryLayout::List {
                PillState::Active
            } else {
                PillState::Idle
            },
            palette,
            cx.listener(|this, _, _, cx| this.persist_library_layout(LibraryLayout::List, cx)),
        ))
}

fn search_box(app: &PeltaApp, palette: ThemePalette, cx: &mut Context<'_, PeltaApp>) -> AnyElement {
    let lang = app.prefs.language;
    let query = app.library_view.search_query.clone();
    let placeholder = t(lang, Key::LibrarySearchPlaceholder);
    let display = if query.is_empty() {
        placeholder.to_owned()
    } else {
        query
    };
    let tone = if app.library_view.search_query.is_empty() {
        TextTone::Muted
    } else {
        TextTone::Normal
    };
    let focus_state = if app.library_view.input_target == InputTarget::Search {
        FieldFocus::Active
    } else {
        FieldFocus::Idle
    };
    text_field(TextField {
        id: "library-search",
        display,
        tone,
        palette,
        focus: app.search_focus(cx),
        focus_state,
        view: cx.entity(),
        on_click: cx.listener(|this, _, window, cx| this.focus_search(window, cx)),
        on_key: cx.listener(|this, event, _, cx| this.on_library_key(event, cx)),
    })
    .into_any_element()
}

/// Shared single-line text field with IME canvas.
pub(crate) struct TextField<C, K> {
    /// Element id.
    pub(crate) id: &'static str,
    /// Visible text.
    pub(crate) display: String,
    /// Placeholder or value colour.
    pub(crate) tone: TextTone,
    /// Active palette.
    pub(crate) palette: ThemePalette,
    /// Focus handle tracked by the field.
    pub(crate) focus: FocusHandle,
    /// Whether the field is focused.
    pub(crate) focus_state: FieldFocus,
    /// Root view that owns the input handler.
    pub(crate) view: Entity<PeltaApp>,
    /// Click handler.
    pub(crate) on_click: C,
    /// Key handler.
    pub(crate) on_key: K,
}

/// Shared single-line text field with IME canvas.
pub(crate) fn text_field<C, K>(field: TextField<C, K>) -> impl IntoElement
where
    C: Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    K: Fn(&gpui::KeyDownEvent, &mut Window, &mut gpui::App) + 'static,
{
    let color = match field.tone {
        TextTone::Muted => field.palette.text_muted,
        TextTone::Normal => field.palette.text,
    };
    let border = match field.focus_state {
        FieldFocus::Active => field.palette.accent,
        FieldFocus::Idle => field.palette.border,
    };
    let focus_for_paint = field.focus.clone();
    let view = field.view;
    div()
        .id(field.id)
        .relative()
        .min_w(px(220.0))
        .flex_1()
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(rgb(field.palette.surface))
        .border_1()
        .border_color(rgb(border))
        .text_color(rgb(color))
        .track_focus(&field.focus)
        .cursor_pointer()
        .on_click(field.on_click)
        .on_key_down(field.on_key)
        .child(field.display)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, cx| {
                    window.handle_input(
                        &focus_for_paint,
                        ElementInputHandler::new(bounds, view.clone()),
                        cx,
                    );
                },
            )
            .absolute()
            .inset_0(),
        )
}
