//! Updates and About Settings section.

use gpui::{
    div, px, rgb, AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled,
};

use super::{
    action_button, field_label, grouped_card, horizontal_row, row_divider, section_group,
    section_intro, ActionKind,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::icons::tabular_nums;
use crate::theme::ThemePalette;
use crate::updates::UpdateStatus;

/// GitHub repository URL opened from About.
const REPO_URL: &str = "https://github.com/leonardobetti/PeltaComicReader";
/// Semantic Versioning specification URL.
const SEMVER_URL: &str = "https://semver.org/";
/// Author Ko-fi support URL.
const KOFI_URL: &str = "https://ko-fi.com/leonardobetti";

/// Render Updates & About.
pub(super) fn render(
    app: &PeltaApp,
    palette: ThemePalette,
    cx: &mut Context<'_, PeltaApp>,
) -> impl IntoElement {
    let lang = app.prefs.language;
    let version = env!("CARGO_PKG_VERSION");
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(section_intro(
            t(lang, Key::SettingsUpdatesTitle),
            t(lang, Key::SettingsUpdatesBody),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupUpdates),
            grouped_card(palette).child(
                horizontal_row()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(status_block(app, palette, lang, cx)),
                    )
                    .child(
                        div().flex_shrink_0().child(action_button(
                            "settings-check-updates",
                            t(lang, Key::SettingsCheckNow),
                            ActionKind::Primary,
                            palette,
                            cx.listener(|this, _, _, cx| this.check_for_updates(cx)),
                        )),
                    ),
            ),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupAbout),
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
                                .child(field_label(t(lang, Key::SettingsVersion), palette))
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(4.0))
                                        .text_xs()
                                        .text_color(rgb(palette.text_muted))
                                        .child(t(lang, Key::SettingsVersionSemverBody))
                                        .child(
                                            div()
                                                .id("settings-open-semver")
                                                .text_color(rgb(palette.accent_text))
                                                .cursor_pointer()
                                                .hover(gpui::Styled::underline)
                                                .on_click(cx.listener(|_, _, _, cx| {
                                                    cx.open_url(SEMVER_URL);
                                                }))
                                                .child("Semantic Versioning"),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(6.0))
                                .bg(rgb(palette.surface_elevated))
                                .border_1()
                                .border_color(rgb(palette.border))
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(palette.text_muted))
                                .font_features(tabular_nums())
                                .child(format!("v{version}")),
                        ),
                )
                .child(row_divider(palette))
                .child(
                    horizontal_row()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(field_label(t(lang, Key::SettingsLicense), palette))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette.text_muted))
                                        .child(t(lang, Key::SettingsLicenseBody)),
                                ),
                        )
                        .child(
                            div().flex_shrink_0().child(action_button(
                                "settings-open-github",
                                t(lang, Key::SettingsGithubRepo),
                                ActionKind::Secondary,
                                palette,
                                cx.listener(|_, _, _, cx| cx.open_url(REPO_URL)),
                            )),
                        ),
                ),
            palette,
        ))
        .child(section_group(
            t(lang, Key::SettingsGroupWhoami),
            grouped_card(palette).child(
                horizontal_row()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgb(palette.text_muted))
                            .child(t(lang, Key::SettingsWhoamiBody)),
                    )
                    .child(
                        div().flex_shrink_0().child(action_button(
                            "settings-open-kofi",
                            "Ko-fi",
                            ActionKind::Secondary,
                            palette,
                            cx.listener(|_, _, _, cx| cx.open_url(KOFI_URL)),
                        )),
                    ),
            ),
            palette,
        ))
}

fn status_block(
    app: &PeltaApp,
    palette: ThemePalette,
    lang: crate::prefs::Language,
    cx: &mut Context<'_, PeltaApp>,
) -> AnyElement {
    match &app.update_status {
        UpdateStatus::Idle => {
            status_text(t(lang, Key::SettingsStatusIdle), palette).into_any_element()
        }
        UpdateStatus::Checking => {
            status_text(t(lang, Key::SettingsStatusChecking), palette).into_any_element()
        }
        UpdateStatus::UpToDate { checked_version } => status_text(
            format!(
                "{} ({checked_version})",
                t(lang, Key::SettingsStatusUpToDate)
            ),
            palette,
        )
        .into_any_element(),
        UpdateStatus::Available {
            version,
            notes,
            download_url,
            release_url,
        } => {
            let open_url = if download_url.trim().is_empty() {
                release_url.clone()
            } else {
                download_url.clone()
            };
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(status_text(
                    format!("{} {version}", t(lang, Key::SettingsStatusAvailable)),
                    palette,
                ))
                .child(field_label(t(lang, Key::SettingsReleaseNotes), palette))
                .child(div().text_sm().text_color(rgb(palette.text_muted)).child(
                    if notes.trim().is_empty() {
                        t(lang, Key::SettingsNoReleaseNotes).to_owned()
                    } else {
                        notes.clone()
                    },
                ))
                .child(action_button(
                    "settings-open-download",
                    t(lang, Key::SettingsOpenDownload),
                    ActionKind::Primary,
                    palette,
                    cx.listener(move |_, _, _, cx| cx.open_url(&open_url)),
                ))
                .into_any_element()
        }
        UpdateStatus::Error(message) => status_text(
            format!("{} {message}", t(lang, Key::SettingsStatusError)),
            palette,
        )
        .into_any_element(),
    }
}

fn status_text(text: impl Into<gpui::SharedString>, palette: ThemePalette) -> impl IntoElement {
    div()
        .text_sm()
        .text_color(rgb(palette.text_muted))
        .child(text.into())
}
