//! First-run onboarding: library folder and library layout only.

use gpui::{
    div, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled,
};

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::prefs::{default_library_suggestion, LibraryLayout};
use crate::theme::ThemePalette;

/// Whether a layout card is the current choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardState {
    /// This layout is selected.
    Selected,
    /// This layout is not selected.
    Idle,
}

/// Visual preview drawn on a layout card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayoutPreview {
    /// Chunky cover tiles.
    Grid,
    /// Compact list rows.
    List,
}

/// Primary or secondary onboarding button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    /// Accent fill.
    Primary,
    /// Quiet surface fill.
    Secondary,
}

/// Render the first-run onboarding screen.
pub(crate) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let gap = app.prefs.density.gap_px();
    let suggestion = default_library_suggestion();
    let folder_caption = if app.prefs.library_root.is_some() {
        t(lang, Key::OnboardingFolderChosen)
    } else {
        t(lang, Key::OnboardingFolderSuggestion)
    };
    let folder_label = app.prefs.library_root.as_ref().map_or_else(
        || {
            if app.folder_skipped {
                t(lang, Key::OnboardingFolderSkipped).to_string()
            } else {
                suggestion.display().to_string()
            }
        },
        |path| path.display().to_string(),
    );

    div()
        .id("onboarding")
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .overflow_y_scroll()
        .bg(rgb(palette.bg))
        .text_color(rgb(palette.text))
        .px(px(48.0))
        .py(px(40.0))
        .child(
            div()
                .w_full()
                .max_w(px(680.0))
                .flex()
                .flex_col()
                .gap(px(gap + 16.0))
                .child(header(lang, palette))
                .child(folder_section(
                    app,
                    palette,
                    lang,
                    folder_caption,
                    folder_label,
                    cx,
                ))
                .child(layout_section(app, palette, lang, cx))
                .child(cta(palette, lang, cx)),
        )
}

fn header(lang: crate::prefs::Language, palette: ThemePalette) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.accent))
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::AppName)),
        )
        .child(
            div()
                .text_3xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::OnboardingTitle)),
        )
        .child(
            div()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::OnboardingSubtitle)),
        )
}

fn folder_section(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    folder_caption: &'static str,
    folder_label: String,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(24.0))
        .rounded(px(16.0))
        .bg(rgb(palette.surface))
        .border_1()
        .border_color(rgb(palette.border))
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::OnboardingFolderTitle)),
        )
        .child(
            div()
                .text_color(rgb(palette.text_muted))
                .child(t(lang, Key::OnboardingFolderBody)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(folder_caption),
                )
                .child(div().child(folder_label)),
        )
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(button(
                    "choose-folder",
                    t(lang, Key::OnboardingChooseFolder),
                    palette,
                    ButtonKind::Primary,
                    cx.listener(|this, _, _, cx| this.choose_library_folder(cx)),
                ))
                .child(button(
                    "skip-folder",
                    t(lang, Key::OnboardingSkipFolder),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.skip_library_folder(cx)),
                )),
        )
        .when(app.folder_skipped, |el| {
            el.child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_muted))
                    .child(t(lang, Key::OnboardingFolderSkipped)),
            )
        })
}

fn layout_section(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let grid_state = if app.prefs.library_layout == LibraryLayout::Grid {
        CardState::Selected
    } else {
        CardState::Idle
    };
    let list_state = if app.prefs.library_layout == LibraryLayout::List {
        CardState::Selected
    } else {
        CardState::Idle
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t(lang, Key::OnboardingLayoutTitle)),
        )
        .child(
            div()
                .flex()
                .gap(px(16.0))
                .child(layout_card(
                    "layout-grid",
                    t(lang, Key::OnboardingLayoutGrid),
                    t(lang, Key::OnboardingLayoutGridBody),
                    grid_state,
                    palette,
                    LayoutPreview::Grid,
                    cx.listener(|this, _, _, cx| this.set_library_layout(LibraryLayout::Grid, cx)),
                ))
                .child(layout_card(
                    "layout-list",
                    t(lang, Key::OnboardingLayoutList),
                    t(lang, Key::OnboardingLayoutListBody),
                    list_state,
                    palette,
                    LayoutPreview::List,
                    cx.listener(|this, _, _, cx| this.set_library_layout(LibraryLayout::List, cx)),
                )),
        )
}

fn layout_card(
    id: &'static str,
    title: &'static str,
    body: &'static str,
    state: CardState,
    palette: ThemePalette,
    preview_kind: LayoutPreview,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let border = if state == CardState::Selected {
        palette.accent
    } else {
        palette.border
    };
    div()
        .id(id)
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(16.0))
        .rounded(px(16.0))
        .bg(rgb(palette.surface))
        .border_2()
        .border_color(rgb(border))
        .cursor_pointer()
        .on_click(on_click)
        .child(preview(preview_kind, palette))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child(body),
        )
}

fn preview(kind: LayoutPreview, palette: ThemePalette) -> impl IntoElement {
    match kind {
        LayoutPreview::Grid => div()
            .flex()
            .gap(px(8.0))
            .child(cover_tile(palette))
            .child(cover_tile(palette))
            .child(cover_tile(palette)),
        LayoutPreview::List => div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(list_row(palette))
            .child(list_row(palette))
            .child(list_row(palette)),
    }
}

fn cover_tile(palette: ThemePalette) -> impl IntoElement {
    div()
        .w(px(52.0))
        .h(px(78.0))
        .rounded(px(6.0))
        .bg(rgb(palette.sidebar_bg))
        .border_1()
        .border_color(rgb(palette.border))
}

fn list_row(palette: ThemePalette) -> impl IntoElement {
    div()
        .h(px(18.0))
        .rounded(px(4.0))
        .bg(rgb(palette.sidebar_bg))
}

fn cta(
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div().flex().justify_end().child(button(
        "get-started",
        t(lang, Key::OnboardingGetStarted),
        palette,
        ButtonKind::Primary,
        cx.listener(|this, _, _, cx| this.finish_onboarding(cx)),
    ))
}

fn button(
    id: &'static str,
    label: &'static str,
    palette: ThemePalette,
    kind: ButtonKind,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, fg, border) = match kind {
        ButtonKind::Primary => (palette.accent, palette.accent_fg, palette.accent),
        ButtonKind::Secondary => (palette.surface_elevated, palette.text, palette.border),
    };
    div()
        .id(id)
        .px(px(16.0))
        .py(px(10.0))
        .rounded(px(10.0))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .border_1()
        .border_color(rgb(border))
        .cursor_pointer()
        .on_click(on_click)
        .child(SharedString::from(label))
}
