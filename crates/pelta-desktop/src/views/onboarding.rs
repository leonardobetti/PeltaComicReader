//! First-run onboarding: library folder, library layout, and language.

use gpui::{
    deferred, div, prelude::*, px, rgb, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use gpui_kit::assets::IconName;

use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::icon;
use crate::prefs::{default_library_suggestion, Language, LibraryLayout};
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
        .on_click(cx.listener(|this, _, _, cx| this.close_language_dropdown(cx)))
        .child(
            div()
                .w_full()
                .max_w(px(476.0))
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(header(lang, palette))
                .child(div().h(px(1.0)).w_full().bg(rgb(palette.border_subtle)))
                .child(folder_section(
                    palette,
                    lang,
                    folder_caption,
                    folder_label,
                    cx,
                ))
                .child(layout_section(app, palette, lang, cx))
                .child(language_section(app, palette, lang, cx))
                .child(cta(palette, lang, cx)),
        )
}

fn header(lang: Language, palette: ThemePalette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .font_weight(FontWeight::BOLD)
                .child(t(lang, Key::AppName)),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text_muted))
                .child("|"),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(palette.text))
                .font_weight(FontWeight::NORMAL)
                .child(t(lang, Key::OnboardingTitle)),
        )
}

fn folder_section(
    palette: ThemePalette,
    lang: Language,
    folder_caption: &'static str,
    folder_label: String,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(15.5))
                        .font_weight(FontWeight::MEDIUM)
                        .child(t(lang, Key::OnboardingFolderTitle)),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(palette.text_muted))
                        .child(t(lang, Key::OnboardingFolderBody)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgb(palette.text_muted))
                                .child(folder_caption),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .truncate()
                                .child(folder_label),
                        ),
                )
                .child(button(
                    "choose-folder",
                    t(lang, Key::OnboardingChooseFolder),
                    palette,
                    ButtonKind::Secondary,
                    cx.listener(|this, _, _, cx| this.choose_library_folder(cx)),
                )),
        )
}

fn layout_section(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: Language,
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
                .text_size(px(15.5))
                .font_weight(FontWeight::MEDIUM)
                .child(t(lang, Key::OnboardingLayoutTitle)),
        )
        .child(
            div()
                .flex()
                .gap(px(16.0))
                .child(layout_card(
                    "layout-grid",
                    t(lang, Key::OnboardingLayoutGrid),
                    grid_state,
                    palette,
                    LayoutPreview::Grid,
                    cx.listener(|this, _, _, cx| this.set_library_layout(LibraryLayout::Grid, cx)),
                ))
                .child(layout_card(
                    "layout-list",
                    t(lang, Key::OnboardingLayoutList),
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
        .rounded(px(4.0))
        .bg(rgb(palette.surface))
        .border_2()
        .border_color(rgb(border))
        .cursor_pointer()
        .hover(move |style| {
            if state == CardState::Selected {
                style
            } else {
                style.bg(palette.sidebar_hover())
            }
        })
        .on_click(on_click)
        .child(
            div()
                .flex()
                .justify_end()
                .child(selection_mark(state, palette)),
        )
        .child(preview(preview_kind, palette))
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .child(title),
        )
}

fn selection_mark(state: CardState, palette: ThemePalette) -> impl IntoElement {
    let mark = div()
        .w(px(18.0))
        .h(px(18.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center();
    if state == CardState::Selected {
        mark.bg(rgb(palette.accent))
            .child(icon(IconName::Check, 12.0, palette.accent_fg))
    } else {
        mark
    }
}

fn preview(kind: LayoutPreview, palette: ThemePalette) -> impl IntoElement {
    match kind {
        LayoutPreview::Grid => div()
            .h(px(78.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(cover_tile(palette))
            .child(cover_tile(palette))
            .child(cover_tile(palette))
            .into_any_element(),
        LayoutPreview::List => div()
            .h(px(78.0))
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(6.0))
            .child(list_row(palette))
            .child(list_row(palette))
            .child(list_row(palette))
            .into_any_element(),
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

fn language_section(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: Language,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let open = app.language_dropdown_open;
    let border = if open { palette.accent } else { palette.border };
    let chevron = if open {
        IconName::ChevronUp
    } else {
        IconName::ChevronDown
    };
    let picker = div()
        .relative()
        .w(px(200.0))
        .child(
            div()
                .id("onboarding-language")
                .w(px(200.0))
                .h(px(38.0))
                .px(px(12.0))
                .rounded(px(5.0))
                .bg(rgb(palette.surface_elevated))
                .border_1()
                .border_color(rgb(border))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .text_sm()
                .cursor_pointer()
                .hover(move |style| style.bg(palette.sidebar_hover()))
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_language_dropdown(cx);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(app.prefs.language.native_label()),
                )
                .child(icon(chevron, 14.0, palette.text_muted)),
        )
        .when(open, |el| {
            el.child(
                deferred(language_menu(app.prefs.language, palette, cx)).with_priority(1),
            )
        });

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(15.5))
                        .font_weight(FontWeight::MEDIUM)
                        .child(t(lang, Key::SettingsLanguage)),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(rgb(palette.text_muted))
                        .child(t(lang, Key::OnboardingLanguageCaption)),
                ),
        )
        .child(picker)
}

fn language_menu(
    current: Language,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let mut menu = div()
        .id("onboarding-language-menu")
        .occlude()
        .absolute()
        .bottom(px(42.0))
        .right(px(0.0))
        .w(px(200.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(4.0))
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
    for (idx, &language) in Language::ALL.iter().enumerate() {
        menu = menu.child(language_option(
            SharedString::from(format!("onboarding-lang-{idx}")),
            language,
            current,
            palette,
            cx,
        ));
    }
    menu
}

fn language_option(
    id: SharedString,
    language: Language,
    current: Language,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let selected = language == current;
    div()
        .id(id)
        .w_full()
        .px(px(8.0))
        .py(px(8.0))
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .cursor_pointer()
        .when(selected, |el| {
            el.bg(rgb(palette.sidebar_active))
                .font_weight(FontWeight::MEDIUM)
        })
        .text_sm()
        .hover(move |style| {
            if selected {
                style
            } else {
                style.bg(palette.sidebar_hover())
            }
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.set_language(language, cx);
        }))
        .child(div().truncate().child(language.native_label()))
        .when(selected, |el| {
            el.child(icon(IconName::Check, 14.0, palette.accent_text))
        })
}

fn cta(palette: ThemePalette, lang: Language, cx: &mut Context<'_, PeltaApp>) -> impl IntoElement {
    div()
        .pt(px(16.0))
        .flex()
        .justify_end()
        .child(button(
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
        })
        .on_click(on_click)
        .child(SharedString::from(label))
}
