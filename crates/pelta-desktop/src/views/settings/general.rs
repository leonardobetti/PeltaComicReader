//! Library and general Settings section.

use gpui::{div, px, rgb, AnyElement, Context, IntoElement, ParentElement, Styled};

use super::{
    action_button, card_row, chip, chip_row, field_label, grouped_card, row_divider, section_group,
    section_intro, ActionKind, ChipState,
};
use crate::app::{CacheClearPrompt, PeltaApp};
use crate::i18n::{t, Key};
use crate::prefs::{default_library_suggestion, Language, LibraryLayout};
use crate::theme::ThemePalette;

/// Render Library & General.
pub(super) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let folder = app.prefs.library_root.as_ref().map_or_else(
        || default_library_suggestion().display().to_string(),
        |path| path.display().to_string(),
    );
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(section_intro(
            t(lang, Key::SettingsGeneralTitle),
            t(lang, Key::SettingsGeneralBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SidebarLibrary),
            grouped_card(palette)
                .child(
                    card_row()
                        .child(field_label(t(lang, Key::SettingsLibraryFolder), palette))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(folder),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .pt(px(2.0))
                                .child(action_button(
                                    "settings-change-folder",
                                    t(lang, Key::SettingsChangeFolder),
                                    ActionKind::Primary,
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.choose_library_folder_now(cx);
                                    }),
                                ))
                                .child(action_button(
                                    "settings-rescan",
                                    t(lang, Key::SettingsRescanLibrary),
                                    ActionKind::Secondary,
                                    palette,
                                    cx.listener(|this, _, _, cx| this.rescan_library(cx)),
                                ))
                                .child(clear_cache_controls(app, palette, lang, cx)),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    card_row()
                        .child(field_label(t(lang, Key::SettingsDefaultLayout), palette))
                        .child(
                            chip_row()
                                .child(chip(
                                    "settings-layout-grid",
                                    t(lang, Key::OnboardingLayoutGrid),
                                    if app.prefs.library_layout == LibraryLayout::Grid {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.persist_library_layout(LibraryLayout::Grid, cx);
                                    }),
                                ))
                                .child(chip(
                                    "settings-layout-list",
                                    t(lang, Key::OnboardingLayoutList),
                                    if app.prefs.library_layout == LibraryLayout::List {
                                        ChipState::Active
                                    } else {
                                        ChipState::Idle
                                    },
                                    palette,
                                    cx.listener(|this, _, _, cx| {
                                        this.persist_library_layout(LibraryLayout::List, cx);
                                    }),
                                )),
                        ),
                ),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupPreferences),
            grouped_card(palette)
                .child(
                    card_row()
                        .child(field_label(t(lang, Key::SettingsLanguage), palette))
                        .child(
                            chip_row()
                                .child(language_chip(
                                    "settings-lang-en",
                                    Language::En,
                                    t(lang, Key::SettingsLangEn),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(language_chip(
                                    "settings-lang-pt",
                                    Language::PtBr,
                                    t(lang, Key::SettingsLangPtBr),
                                    app,
                                    palette,
                                    cx,
                                ))
                                .child(language_chip(
                                    "settings-lang-es",
                                    Language::Es,
                                    t(lang, Key::SettingsLangEs),
                                    app,
                                    palette,
                                    cx,
                                )),
                        ),
                )
                .child(row_divider(palette))
                .child(card_row().child(action_button(
                    "settings-rerun-onboarding",
                    t(lang, Key::SettingsRunOnboarding),
                    ActionKind::Secondary,
                    palette,
                    cx.listener(|this, _, _, cx| this.rerun_onboarding(cx)),
                ))),
            palette,
        ))
}

fn language_chip(
    id: &'static str,
    language: Language,
    label: &'static str,
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    chip(
        id,
        label,
        if app.prefs.language == language {
            ChipState::Active
        } else {
            ChipState::Idle
        },
        palette,
        cx.listener(move |this, _, _, cx| this.set_language(language, cx)),
    )
    .into_any_element()
}

fn clear_cache_controls(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: Language,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    match app.cache_clear_prompt {
        CacheClearPrompt::Idle => action_button(
            "settings-clear-cache",
            t(lang, Key::SettingsClearCoverCache),
            ActionKind::Secondary,
            palette,
            cx.listener(|this, _, _, cx| this.prompt_clear_cover_cache(cx)),
        )
        .into_any_element(),
        CacheClearPrompt::Confirming => div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(palette.text_muted))
                    .child(t(lang, Key::SettingsClearCacheConfirm)),
            )
            .child(action_button(
                "settings-clear-cache-confirm",
                t(lang, Key::SettingsClearCacheAction),
                ActionKind::Primary,
                palette,
                cx.listener(|this, _, _, cx| this.confirm_clear_cover_cache(cx)),
            ))
            .child(action_button(
                "settings-clear-cache-cancel",
                t(lang, Key::LibraryCancel),
                ActionKind::Secondary,
                palette,
                cx.listener(|this, _, _, cx| this.cancel_clear_cover_cache(cx)),
            ))
            .into_any_element(),
    }
}
