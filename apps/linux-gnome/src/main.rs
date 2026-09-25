//! Pelta Comic Reader — GTK4 + WebKitGTK6 shell (Linux / Flatpak).
//!
//! Wayland-native only. Embeds the shared `apps/web` UI via a custom
//! `pelta://` URI scheme (same idea as a local secure origin such as https://localhost),
//! so Vite's absolute `/assets/…` paths resolve correctly.
//!
//! Loading `file://…/index.html` breaks CSS/JS because `/assets/foo.css`
//! becomes `file:///assets/foo.css` (disk root), not the app bundle.

use std::fs;
use std::path::{Path, PathBuf};

use adw::prelude::*;
use webkit6::prelude::*;
use webkit6::{
    UserContentInjectedFrames, UserContentManager, UserScript, UserScriptInjectionTime, WebContext,
    WebView,
};

const APP_ID: &str = "com.pelta.ComicReader";
const APP_TITLE: &str = "Pelta Comic Reader";
/// Custom scheme document root for the synced web UI (absolute Vite paths).
const PELTA_SCHEME: &str = "pelta";
const PELTA_HOME: &str = "pelta://localhost/index.html";

fn main() {
    let app = adw::Application::builder().application_id(APP_ID).build();

    // Follow the system light/dark preference (Adwaita default). The web UI
    // already reacts to `prefers-color-scheme` on its own.
    app.connect_startup(|_| {
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::Default);
    });

    app.connect_activate(|app| {
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title(APP_TITLE)
            .default_width(1100)
            .default_height(800)
            .build();

        // Keep the shell neutral: no custom CSS. Adwaita's window background
        // follows light/dark, matching the web UI's own prefers-color-scheme
        // colours (a hard-coded #111 clashed with light mode).

        let manager = UserContentManager::new();
        // Desktop Linux: no comic file size cap (the browser build keeps its cap).
        let no_cap = UserScript::new(
            "window.__PELTA_NO_FILE_CAP__ = true; window.__PELTA_LINUX_GNOME__ = true;",
            UserContentInjectedFrames::AllFrames,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        );
        manager.add_script(&no_cap);

        let context = WebContext::new();
        let web_root = web_ui_root();
        let uri = if let Some(root) = web_root {
            register_pelta_scheme(&context, root);
            PELTA_HOME.to_string()
        } else {
            eprintln!(
                "[pelta-linux-gnome] No UI under {}/web. Run: bun run --filter @pelta/linux-gnome sync:web",
                resource_root().display()
            );
            path_to_file_uri(&resource_root().join("index.html"))
        };

        let webview = WebView::builder()
            .web_context(&context)
            .user_content_manager(&manager)
            .build();

        if let Some(settings) = webkit6::prelude::WebViewExt::settings(&webview) {
            settings.set_enable_write_console_messages_to_stdout(true);
            settings.set_javascript_can_access_clipboard(true);
        }

        eprintln!("[pelta-linux-gnome] loading {uri}");
        webview.load_uri(&uri);

        // adw::ApplicationWindow has no titlebar slot: header bar on top,
        // web view as the content (same layout as the default GTK titlebar).
        let header = adw::HeaderBar::new();
        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.add_top_bar(&header);
        toolbar_view.set_content(Some(&webview));

        window.set_content(Some(&toolbar_view));
        window.present();
    });

    // Wayland only: refuse X11/XWayland before GTK/GDK initialises (in run).
    ensure_wayland_only();

    app.run();
}

/// Document root for the synced web build (`resources/web`).
fn web_ui_root() -> Option<PathBuf> {
    let root = resource_root().join("web");
    if root.join("index.html").is_file() {
        Some(root)
    } else {
        None
    }
}

/// Serve bundled UI over `pelta://localhost/…` so `/assets` and `/vendor` work.
fn register_pelta_scheme(context: &WebContext, web_root: PathBuf) {
    if let Some(sm) = context.security_manager() {
        // Treat like https://localhost — modules, workers, and WASM need this.
        sm.register_uri_scheme_as_secure(PELTA_SCHEME);
        sm.register_uri_scheme_as_cors_enabled(PELTA_SCHEME);
    }

    context.add_path_to_sandbox(&web_root, true);

    let root = web_root;
    context.register_uri_scheme(PELTA_SCHEME, move |request| {
        let req_path = request.path().unwrap_or_else(|| "/".into());
        let rel = req_path.trim_start_matches('/');
        let rel = if rel.is_empty() { "index.html" } else { rel };

        let Some(file) = resolve_under_root(&root, rel) else {
            finish_not_found(request, &format!("missing {rel}"));
            return;
        };

        match fs::read(&file) {
            Ok(bytes) => {
                let len = bytes.len() as i64;
                let mime = mime_for(&file);
                let gbytes = glib::Bytes::from_owned(bytes);
                let stream = gio::MemoryInputStream::from_bytes(&gbytes);
                // Set Content-Type as an HTTP header too: fetch-based checks such as
                // WebAssembly.instantiateStreaming read the header, not just the MIME type.
                let response = webkit6::URISchemeResponse::new(&stream, len);
                response.set_content_type(mime);
                let headers =
                    webkit6::soup::MessageHeaders::new(webkit6::soup::MessageHeadersType::Response);
                headers.append("Content-Type", mime);
                response.set_http_headers(headers);
                request.finish_with_response(&response);
            }
            Err(err) => finish_not_found(request, &err.to_string()),
        }
    });
}

fn resolve_under_root(root: &Path, rel: &str) -> Option<PathBuf> {
    if rel.split('/').any(|p| p == "..") {
        return None;
    }
    let candidate = root.join(rel);
    let Ok(canon_root) = root.canonicalize() else {
        return candidate.is_file().then_some(candidate);
    };
    match candidate.canonicalize() {
        Ok(p) if p.starts_with(&canon_root) && p.is_file() => Some(p),
        _ => None,
    }
}

fn finish_not_found(request: &webkit6::URISchemeRequest, msg: &str) {
    eprintln!("[pelta-linux-gnome] {PELTA_SCHEME}:// 404: {msg}");
    let mut error = glib::Error::new(gio::IOErrorEnum::NotFound, msg);
    request.finish_error(&mut error);
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "wasm" => "application/wasm",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "map" => "application/json",
        _ => "application/octet-stream",
    }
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

/// Pelta's Linux shell is Wayland only. Never fall back to X11/XWayland:
/// exit with a clear message when no Wayland session is available, then
/// restrict GDK to the Wayland backend.
fn ensure_wayland_only() {
    const MSG: &str = "Pelta requires a Wayland session; X11/XWayland is not supported.";

    let backend = std::env::var("GDK_BACKEND").unwrap_or_default();
    let backend_ok = backend.is_empty()
        || backend
            .split(',')
            .all(|b| matches!(b.trim(), "wayland" | ""));
    let wayland_display = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());

    if !backend_ok || !wayland_display {
        eprintln!("[pelta-linux-gnome] {MSG}");
        if !backend_ok {
            eprintln!("[pelta-linux-gnome] GDK_BACKEND={backend} is not allowed.");
        }
        if !wayland_display {
            eprintln!("[pelta-linux-gnome] WAYLAND_DISPLAY is not set.");
        }
        std::process::exit(1);
    }

    gtk4::gdk::set_allowed_backends("wayland");
}
