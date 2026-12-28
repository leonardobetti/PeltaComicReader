//! Pelta Comic Reader desktop shell.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod i18n;
mod icons;
mod nav;
mod prefs;
mod theme;
mod updates;
mod views;

use std::io::{self, Write};

use pelta_core::AppSettings;

use crate::i18n::{t, Key};
use crate::nav::parse_cli_args;
use crate::prefs::{DesktopPrefs, Language};

fn main() {
    let cli = parse_cli_args(std::env::args_os());
    if cli.help {
        let _ = writeln!(io::stdout(), "{}", t(Language::En, Key::CliHelp));
        return;
    }

    let prefs = DesktopPrefs::default_prefs_path()
        .and_then(|path| DesktopPrefs::load_from_path(path).ok())
        .unwrap_or_default();
    let settings = AppSettings::default_config_path()
        .and_then(|path| AppSettings::load_from_path(path).ok())
        .unwrap_or_default();

    app::run(prefs, settings, &cli);
}
