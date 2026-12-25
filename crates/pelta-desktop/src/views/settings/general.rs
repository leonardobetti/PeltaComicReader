//! Library Settings section.

use gpui::{div, prelude::*, px, rgb, Context, IntoElement, ParentElement, Styled};

use super::{
    action_button, field_label, ghost_button, grouped_card, horizontal_row, row_divider,
    section_group, section_intro, segment_item, segmented_control, ActionKind, ChipState,
};
use crate::app::{CacheClearPrompt, PeltaApp};
use crate::i18n::{t, Key};
use crate::prefs::{default_library_suggestion, LibraryLayout};
use crate::theme::ThemePalette;

/// Render Library settings.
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
                    horizontal_row()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(field_label(t(lang, Key::SettingsLibraryFolder), palette))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette.text_muted))
                                        .truncate()
                                        .child(folder),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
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
                                .child(action_button(
                                    "settings-clear-cache",
                                    t(lang, Key::SettingsClearCoverCache),
                                    ActionKind::Secondary,
                                    palette,
                                    cx.listener(|this, _, _, cx| this.prompt_clear_cover_cache(cx)),
                                )),
                        ),
                )
                .when(
                    app.cache_clear_prompt == CacheClearPrompt::Confirming,
                    |card| {
                        card.child(row_divider(palette)).child(
                            div()
                                .px(px(20.0))
                                .py(px(12.0))
                                .bg(palette.sidebar_hover())
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_sm()
                                        .text_color(rgb(palette.text))
                                        .child(t(lang, Key::SettingsClearCacheConfirm)),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(action_button(
                                            "settings-clear-cache-cancel",
                                            t(lang, Key::LibraryCancel),
                                            ActionKind::Secondary,
                                            palette,
                                            cx.listener(|this, _, _, cx| {
                                                this.cancel_clear_cover_cache(cx);
                                            }),
                                        ))
                                        .child(action_button(
                                            "settings-clear-cache-confirm",
                                            t(lang, Key::SettingsClearCacheAction),
                                            ActionKind::Primary,
                                            palette,
                                            cx.listener(|this, _, _, cx| {
                                                this.confirm_clear_cover_cache(cx);
                                            }),
                                        )),
                                ),
                        )
                    },
                )
                .child(row_divider(palette))
                .child(
                    horizontal_row()
                        .child(field_label(t(lang, Key::SettingsDefaultLayout), palette))
                        .child(
                            segmented_control(palette)
                                .child(segment_item(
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
                                .child(segment_item(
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
        .child(ghost_button(
            "settings-rerun-onboarding",
            t(lang, Key::SettingsRunOnboarding),
            palette,
            cx.listener(|this, _, _, cx| this.rerun_onboarding(cx)),
        ))
}
