//! Minimal library toolbar: breadcrumbs, search, layout toggle, and Add Comics.

use gpui::ElementInputHandler;
use gpui::{
    canvas, div, px, rgb, AnyElement, Context, Entity, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window,
};
use gpui_kit::assets::IconName;

use super::InputTarget;
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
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
                    palette.accent_text
                }))
                .font_weight(FontWeight::MEDIUM)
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

    let scanning_label = if app.library_view.is_scanning {
        t(lang, Key::LibraryScanning)
    } else {
        ""
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .px(px(38.0))
        .pt(px(20.0))
        .pb(px(12.0))
        .child(crumb_row)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(search_box(app, palette, cx))
                .child(layout_toggle(app, palette, cx))
                .child(
                    div()
                        .w(px(220.0))
                        .h(px(34.0))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .text_size(px(12.5))
                        .text_color(rgb(palette.accent_text))
                        .child(scanning_label),
                )
                .child(div().flex_1())
                .child(action_button(
                    "tb-new-folder",
                    t(lang, Key::LibraryNewFolder),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, window, cx| {
                        this.open_new_folder_dialog(window, cx);
                    }),
                ))
                .child(add_comics_button(lang, palette, cx)),
        )
}

/// Visual weight of an action button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonKind {
    /// Accent fill.
    Primary,
    /// Quiet surface fill.
    Secondary,
    /// Destructive fill.
    Danger,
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
) -> gpui::Stateful<gpui::Div> {
    let (bg, fg, border) = match kind {
        ButtonKind::Primary => (palette.accent, palette.accent_fg, palette.accent),
        ButtonKind::Secondary => (palette.surface, palette.text, palette.border),
        ButtonKind::Danger => (
            palette.danger,
            contrasting_on(palette.danger),
            palette.danger,
        ),
    };
    div()
        .id(id)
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
        .hover(move |style| match kind {
            ButtonKind::Primary => style.bg(rgb(palette.accent_hover)),
            ButtonKind::Secondary => style.bg(palette.sidebar_hover()),
            ButtonKind::Danger => style,
        })
        .on_click(on_click)
        .child(label)
}

fn contrasting_on(color: u32) -> u32 {
    if crate::theme::relative_luminance(color) > 0.179 {
        0x0016_1614
    } else {
        0x00ff_ffff
    }
}

fn add_comics_button(
    lang: crate::prefs::Language,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .id("tb-add")
        .h(px(34.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .bg(rgb(palette.accent))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(palette.accent_fg))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(palette.accent_hover)))
        .on_click(cx.listener(|this, _, _, cx| this.add_comics(cx)))
        .child(t(lang, Key::LibraryAddComics))
}

fn layout_toggle(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .flex()
        .h(px(34.0))
        .rounded(px(5.0))
        .border_1()
        .border_color(rgb(palette.border))
        .overflow_hidden()
        .child(layout_icon_button(
            "layout-grid",
            IconName::LayoutGrid,
            layout_state(app.prefs.library_layout, LibraryLayout::Grid),
            palette,
            cx.listener(|this, _, _, cx| this.persist_library_layout(LibraryLayout::Grid, cx)),
        ))
        .child(layout_icon_button(
            "layout-list",
            IconName::List,
            layout_state(app.prefs.library_layout, LibraryLayout::List),
            palette,
            cx.listener(|this, _, _, cx| this.persist_library_layout(LibraryLayout::List, cx)),
        ))
}

/// Whether a layout toggle is the current library layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayoutToggle {
    /// This layout is selected.
    Active,
    /// This layout is not selected.
    Idle,
}

fn layout_state(current: LibraryLayout, candidate: LibraryLayout) -> LayoutToggle {
    if current == candidate {
        LayoutToggle::Active
    } else {
        LayoutToggle::Idle
    }
}

fn layout_icon_button(
    id: &'static str,
    glyph: IconName,
    state: LayoutToggle,
    palette: ThemePalette,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg) = if state == LayoutToggle::Active {
        (palette.surface_elevated, palette.text)
    } else {
        (palette.surface, palette.text_muted)
    };
    div()
        .id(id)
        .w(px(34.0))
        .h(px(34.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(bg))
        .cursor_pointer()
        .hover(move |style| style.bg(palette.sidebar_hover()))
        .on_click(on_click)
        .child(icon(glyph, 14.0, fg))
}

fn search_box(app: &PeltaApp, palette: ThemePalette, cx: &mut Context<'_, PeltaApp>) -> AnyElement {
    let lang = app.prefs.language;
    let query = app.library_view.search_query.clone();
    let placeholder = t(lang, Key::LibrarySearchPlaceholder);
    let empty = query.is_empty();
    let display = if empty { placeholder.to_owned() } else { query };
    let color = if empty {
        palette.text_muted
    } else {
        palette.text
    };
    let border = if app.library_view.input_target == InputTarget::Search {
        palette.accent
    } else {
        palette.border
    };
    let focus = app.search_focus(cx);
    let focus_for_paint = focus.clone();
    let view = cx.entity();
    let mut field = div()
        .id("library-search")
        .relative()
        .h(px(34.0))
        .min_w(px(220.0))
        .flex_1()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(10.0))
        .rounded(px(5.0))
        .overflow_hidden()
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(border))
        .text_size(px(12.5))
        .text_color(rgb(color))
        .track_focus(&focus)
        .cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| this.focus_search(window, cx)))
        .on_key_down(cx.listener(|this, event, _, cx| this.on_library_key(event, cx)))
        .child(icon(IconName::Search, 14.0, palette.text_muted))
        .child(div().flex_1().min_w_0().truncate().child(display))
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
        );
    if !empty {
        field = field.child(
            div()
                .id("library-search-clear")
                .w(px(28.0))
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(move |style| style.bg(palette.sidebar_hover()))
                .on_click(cx.listener(|this, event, _, cx| {
                    cx.stop_propagation();
                    this.clear_library_search(cx);
                    let _ = event;
                }))
                .child(icon(IconName::X, 14.0, palette.text_muted)),
        );
    }
    field.into_any_element()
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
        .h(px(34.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded(px(5.0))
        .bg(rgb(field.palette.surface))
        .border_1()
        .border_color(rgb(border))
        .text_size(px(12.5))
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
