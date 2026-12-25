//! Frozen navigation bus and CLI argument parser.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::prefs::DesktopPrefs;

/// How a comic is opened in the reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ComicSource {
    /// Comic already indexed in the library.
    Library {
        /// SQLite comic id.
        comic_id: i64,
        /// Absolute path on disk.
        path: PathBuf,
    },
    /// File opened from the CLI or a file picker, outside library identity.
    Standalone(PathBuf),
}

/// Settings sidebar sections. Frozen for PR-7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    /// Library folder, layout, language.
    General,
    /// Reading mode, direction, fit.
    Reading,
    /// Scaling and image filters.
    Image,
    /// Theme, presets, accent, density.
    Appearance,
    /// Interface language selection.
    Language,
    /// Customizable keyboard shortcuts.
    Keyboard,
    /// Update checker and about.
    Updates,
}

/// Top-level application route. Frozen for PR-5 / PR-6 / PR-7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AppRoute {
    /// First-run library folder + layout.
    Onboarding,
    /// Library browser. `folder` is a relative path inside the root.
    Library {
        /// Current folder, or `None` for the library root.
        folder: Option<String>,
    },
    /// Immersive reader.
    Reader(ComicSource),
    /// Settings, opened on a section.
    Settings(SettingsSection),
}

/// Parsed process arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct CliArgs {
    /// Comic path passed on the command line, if any.
    pub(crate) comic_path: Option<PathBuf>,
    /// `--help` / `-h`.
    pub(crate) help: bool,
}

/// Parse CLI arguments. The first non-flag argument is treated as a comic path.
pub(crate) fn parse_cli_args<I, S>(args: I) -> CliArgs
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let mut parsed = CliArgs::default();
    let mut iter = args.into_iter().map(Into::into);
    let _ = iter.next();
    for arg in iter {
        let text = arg.to_string_lossy();
        if text == "--help" || text == "-h" {
            parsed.help = true;
            continue;
        }
        if text.starts_with('-') {
            continue;
        }
        if parsed.comic_path.is_none() {
            parsed.comic_path = Some(PathBuf::from(arg));
        }
    }
    parsed
}

/// Choose the first route from prefs and CLI.
pub(crate) fn initial_route(prefs: &DesktopPrefs, cli: &CliArgs) -> AppRoute {
    if let Some(path) = &cli.comic_path {
        return AppRoute::Reader(ComicSource::Standalone(path.clone()));
    }
    if prefs.onboarding_completed {
        AppRoute::Library { folder: None }
    } else {
        AppRoute::Onboarding
    }
}

/// True when the compact sidebar should be visible.
pub(crate) fn sidebar_visible(route: &AppRoute) -> bool {
    matches!(route, AppRoute::Library { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comic_path_skips_onboarding() {
        let cli = parse_cli_args(["pelta-desktop", "/tmp/book.cbz"]);
        assert_eq!(cli.comic_path, Some(PathBuf::from("/tmp/book.cbz")));
        let prefs = DesktopPrefs::default();
        assert_eq!(
            initial_route(&prefs, &cli),
            AppRoute::Reader(ComicSource::Standalone(PathBuf::from("/tmp/book.cbz")))
        );
    }

    #[test]
    fn no_args_starts_onboarding_when_incomplete() {
        let cli = parse_cli_args(["pelta-desktop"]);
        assert_eq!(cli.comic_path, None);
        let incomplete = DesktopPrefs::default();
        assert_eq!(initial_route(&incomplete, &cli), AppRoute::Onboarding);
        let complete = DesktopPrefs {
            onboarding_completed: true,
            ..DesktopPrefs::default()
        };
        assert_eq!(
            initial_route(&complete, &cli),
            AppRoute::Library { folder: None }
        );
    }

    #[test]
    fn help_flag_is_recognised() {
        let cli = parse_cli_args(["pelta-desktop", "--help"]);
        assert!(cli.help);
        assert_eq!(cli.comic_path, None);
    }

    #[test]
    fn sidebar_is_library_only() {
        assert!(sidebar_visible(&AppRoute::Library { folder: None }));
        assert!(sidebar_visible(&AppRoute::Library {
            folder: Some("Series".into())
        }));
        assert!(!sidebar_visible(&AppRoute::Settings(
            SettingsSection::General
        )));
        assert!(!sidebar_visible(&AppRoute::Onboarding));
        assert!(!sidebar_visible(&AppRoute::Reader(
            ComicSource::Standalone(PathBuf::from("/tmp/book.cbz"))
        )));
    }
}
