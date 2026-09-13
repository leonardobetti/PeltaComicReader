//! Pelta Comic Reader — GTK4 + WebKitGTK6 shell (Linux / Flatpak).
//!
//! Wayland-native only. Embeds the shared `apps/web` UI when present under
//! `resources/web/`, otherwise shows a Hello WebKit placeholder.

use std::path::{Path, PathBuf};

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};
use webkit6::prelude::*;
use webkit6::{
    UserContentInjectedFrames, UserContentManager, UserScript, UserScriptInjectionTime, WebView,
};

const APP_ID: &str = "com.pelta.ComicReader";
const APP_TITLE: &str = "Pelta Comic Reader";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();

    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title(APP_TITLE)
            .default_width(1100)
            .default_height(800)
            .build();

        // Prefer dark chrome only when the page requests it — keep shell neutral.
        let provider = CssProvider::new();
        provider.load_from_string("window { background: #111; }");
        if let Some(display) = gtk4::gdk::Display::default() {
            gtk4::style_context_add_provider_for_display(
                &display,
                &provider,
                STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        // Own the manager up front (official webkit6 pattern) so we can register
        // scripts / message handlers without dealing with Option from the getter.
        let manager = UserContentManager::new();
        // Desktop Linux: no comic file size cap (browser/Capacitor keep theirs).
        let no_cap = UserScript::new(
            "window.__PELTA_NO_FILE_CAP__ = true; window.__PELTA_LINUX_GNOME__ = true;",
            UserContentInjectedFrames::AllFrames,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        );
        manager.add_script(&no_cap);

        let webview = WebView::builder()
            .user_content_manager(&manager)
            .build();

        let uri = startup_uri();
        eprintln!("[pelta-linux-gnome] loading {uri}");
        webview.load_uri(&uri);

        window.set_child(Some(&webview));
        window.present();
    });

    app.run();
}

/// Resolve bundled HTML: prefer synced web app, else Hello placeholder.
fn startup_uri() -> String {
    let root = resource_root();
    let web_index = root.join("web").join("index.html");
    let hello = root.join("index.html");

    let path = if web_index.is_file() {
        web_index
    } else if hello.is_file() {
        hello
    } else {
        eprintln!(
            "[pelta-linux-gnome] No UI found under {}. Run: bun run --filter @pelta/linux-gnome sync:web",
            root.display()
        );
        hello
    };

    path_to_file_uri(&path)
}

fn resource_root() -> PathBuf {
    if let Ok(root) = std::env::var("PELTA_RESOURCE_ROOT") {
        return PathBuf::from(root);
    }
    // Flatpak install layout
    let flatpak = PathBuf::from("/app/share/pelta");
    if flatpak.is_dir() {
        return flatpak;
    }
    // Cargo project resources/ next to this crate
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources")
}

fn path_to_file_uri(path: &Path) -> String {
    let abs = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    format!("file://{}", abs.display())
}
