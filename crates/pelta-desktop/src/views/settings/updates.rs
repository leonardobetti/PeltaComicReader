//! Updates and About Settings section.

use gpui::{div, px, rgb, AnyElement, Context, IntoElement, ParentElement, Styled};

use super::{
    action_button, card, field_label, section_intro, toggle_row, ActionKind, ToggleState,
};
use crate::app::PeltaApp;
use crate::i18n::{t, Key};
use crate::theme::ThemePalette;
use crate::updates::UpdateStatus;

/// GitHub repository URL opened from About.
const REPO_URL: &str = "https://github.com/leonardobetti/PeltaComicReader";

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
        .child(
            card(palette)
                .child(field_label(t(lang, Key::SettingsVersion), palette))
                .child(div().child(version))
                .child(field_label(t(lang, Key::SettingsLicense), palette))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(palette.text_muted))
                        .child(t(lang, Key::SettingsLicenseBody)),
                )
                .child(action_button(
                    "settings-open-github",
                    t(lang, Key::SettingsGithubRepo),
                    ActionKind::Secondary,
                    palette,
                    cx.listener(|_, _, _, cx| cx.open_url(REPO_URL)),
                )),
        )
        .child(
            card(palette)
                .child(action_button(
                    "settings-check-updates",
                    t(lang, Key::SettingsCheckNow),
                    ActionKind::Primary,
                    palette,
                    cx.listener(|this, _, _, cx| this.check_for_updates(cx)),
                ))
                .child(status_block(app, palette, lang, cx))
                .child(toggle_row(
                    "settings-check-startup",
                    t(lang, Key::SettingsCheckOnStartup),
                    t(lang, Key::SettingsCheckOnStartupCaption),
                    if app.prefs.check_updates_on_startup {
                        ToggleState::On
                    } else {
                        ToggleState::Off
                    },
                    palette,
                    cx.listener(|this, _, _, cx| this.toggle_check_updates_on_startup(cx)),
                )),
        )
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
