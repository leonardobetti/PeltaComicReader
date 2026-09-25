# Linux GNOME GTK4 + WebKitGTK6 + Flatpak Implementation Plan

**Status:** Complete (Phase 5 done — Flatpak is the only Linux desktop ship path)  
**Target:** Linux-only distribution via Flatpak on org.gnome.Platform  
**Unchanged:** macOS/Windows remain Tauri; Android remains Capacitor (at the time of writing)  

> Maintainer/agent guide: see [`README.md`](./README.md) for the live architecture. This PLAN.md is the historical design record.
>
> **Note (2026-09-25):** references below to `apps/capacitor` / Capacitor Android are historical. That app has since moved to [leonardobetti/pelta-cbr-android](https://github.com/leonardobetti/pelta-cbr-android) (frozen); Android returns in Pelta v2.0.

---

## 1. Decision Summary

### Problem Statement
AppImage builds on Linux have repeatedly failed with Wayland/WebKit SIGSEGV crashes. The current Tauri approach using older GTK3/WebKit2GTK is not Wayland-native and conflicts with modern GNOME environments.

### Solution Architecture
- **Linux distribution:** Official GNOME stack via Flatpak
  - Runtime: `org.gnome.Platform` (Wayland-native)
  - Toolkit: GTK 4 + WebKitGTK 6.0
  - Rust bindings: `gtk4` + `webkit6` crates
- **Other platforms unchanged:**
  - macOS/Windows: Continue using Tauri (apps/tauri)
  - Android: Continue using Capacitor (apps/capacitor)
- **Distribution strategy:**
  - Primary: Flatpak (`.flatpak` bundle + Flathub submission ready)
  - Secondary (future): Native `.deb` / `.rpm` packages
  - Deprecated: AppImage (mark deprecated, stop building once Flatpak ships)

### Key Principles
- **Same web UI:** Reuse `apps/web` frontend (identical reader experience)
- **Thin native shell:** Minimal GTK4 + WebKitGTK6 wrapper per platform
- **Offline-first:** All comic reading happens locally, no network required
- **GNOME integration:** Native file picker portals, Wayland support, HiDPI

---

## 2. Architecture

### 2.1 Project Structure

```
apps/linux-gnome/
├── PLAN.md                          # This document
├── README.md                        # Brief pointer to PLAN.md
├── Cargo.toml                       # Rust workspace or binary crate
├── src/
│   ├── main.rs                      # GTK4 ApplicationWindow + WebView setup
│   ├── bridge.rs                    # JS ↔ Rust message bridge
│   ├── comic.rs                     # Comic archive handling (port from Tauri)
│   └── downscale.rs                 # Image downscaling (port from Tauri)
├── resources/                       # Bundled web app assets
│   └── web/                         # Built output from apps/web
├── packaging/
│   ├── com.pelta.ComicReader.yml    # Flatpak manifest
│   ├── com.pelta.ComicReader.desktop # Desktop entry
│   ├── com.pelta.ComicReader.metainfo.xml # AppStream metadata
│   └── icons/                       # Icon set (16x16 to 512x512)
└── scripts/
    └── generate-cargo-sources.sh    # Flatpak offline Cargo source generator
```

### 2.2 Native Shell (GTK4 + WebKitGTK6)

**Core components:**
- `gtk4::Application` — GNOME application lifecycle
- `gtk4::ApplicationWindow` — Main window container
- `webkit6::WebView` — WebKitGTK 6.0 web view
- `webkit6::UserContentManager` — JS ↔ Rust bridge via message handlers

**WebView asset loading:**
- **Option A (recommended):** Custom URI scheme (`pelta://`) via `webkit6::URISchemeRequest`
  - Pros: Proper CSP, clean URLs, security isolation
  - Cons: Requires scheme handler implementation
- **Option B:** Local `file://` with bundled resources
  - Pros: Simpler initial implementation
  - Cons: CSP restrictions, path leakage

**Recommendation:** Start with Option B (file://) for Phase 1–2, migrate to Option A (pelta://) in Phase 3.

### 2.3 JavaScript ↔ Rust Bridge

Port existing Tauri `invoke` commands to WebKit message handlers.

**Tauri commands to port (from `apps/tauri/src-tauri/src/lib.rs`):**
1. `open_comic(path: String)` → `ComicInfo`
2. `get_page(index: usize)` → `Vec<u8>` (base64 encoded for JS)
3. `get_pages(indices: Vec<usize>)` → `Vec<PageBytes>`
4. `close_comic()` → `()`
5. `read_file_bytes(path: String)` → `Vec<u8>`

**Bridge architecture:**

```rust
// webkit6 UserContentManager message handler
let manager = webkit6::UserContentManager::new();
manager.register_script_message_handler("pelta", None);

manager.connect_script_message_received(None, |_, _, message| {
    let json = message.to_json().to_string();
    // Parse command { method: "open_comic", args: { path: "/path" } }
    // Execute Rust function
    // Return result via webview.evaluate_javascript()
});

// JavaScript side (apps/web)
window.webkit.messageHandlers.pelta.postMessage({
    id: requestId,
    method: "open_comic",
    args: { path: "/home/user/comic.cbz" }
});
```

**Alternative bridge implementations:**
- **Option 1 (recommended):** WebKit `UserContentManager` script message handlers
- **Option 2:** WebKit `evaluate_javascript()` + custom protocol
- **Option 3:** IPC via Unix socket (overkill for simple commands)

### 2.4 Flatpak Application ID

**Proposed ID:** `com.pelta.ComicReader`

**Rationale:**
- Matches Tauri identifier `com.pelta.comicreader` (note casing difference)
- Flatpak convention: reverse DNS with capitals in final segment
- Consistent with desktop file and AppStream metadata

**Files requiring this ID:**
- Flatpak manifest: `com.pelta.ComicReader.yml`
- Desktop entry: `com.pelta.ComicReader.desktop`
- AppStream metadata: `com.pelta.ComicReader.metainfo.xml`
- GTK Application ID: `APPLICATION_ID = "com.pelta.ComicReader"`

### 2.5 File Permissions & Portals

**Required Flatpak permissions (finish-args):**
```yaml
finish-args:
  # Display — Wayland ONLY (no X11 / fallback-x11 — security principle)
  - --socket=wayland
  - --share=ipc
  - --device=dri  # GPU acceleration for WebKit

  # File access (prefer portals over filesystem grants)
  # Portal-only: user opens files via FileChooser / <input type=file>
  # - --filesystem=xdg-documents:ro  # avoided on purpose
```

**File picker implementation:**
- Use `ashpd` crate for portal access OR
- Use `gtk4::FileChooserNative` (automatically uses portal on Flatpak)

**Security principle:** Prefer portals over broad filesystem access. Let user grant access per-file.

---

## 3. Phased Implementation (Cursor-Ready)

Each phase has: **Goal**, **Files to touch**, **Done-when criteria**, **Risks**.

### Phase 0: Audit & Freeze AppImage

**Goal:** Inventory existing functionality and mark AppImage as deprecated.

**Tasks:**
1. Audit Tauri command surface (done above: 5 commands)
2. Document web app build process (`apps/web/package.json` scripts)
3. Verify WASM CBR handling (check if `apps/web` bundles WASM or relies on native)
4. Identify file permission requirements (comics can be anywhere on filesystem)
5. Mark AppImage deprecated in release notes

**Files to touch:**
- None (audit only)
- Optional: Add deprecation notice to `apps/tauri/README.md`

**Done when:**
- [ ] Full list of Tauri commands documented (5 commands above)
- [ ] Web app build process understood (`bun run build`)
- [ ] WASM dependency status known (likely none; native RAR via `unrar-ng`)
- [ ] File access patterns documented (user selects file, app reads)

**Risks:**
- Overlooking a critical Tauri plugin (current plugins: opener, dialog, haptics, os)
- Missing WASM dependencies in web app

---

### Phase 1: GTK4 + WebKit6 Skeleton

**Goal:** Display a "Hello WebKit" window loading local HTML.

**Files to create:**
```
apps/linux-gnome/Cargo.toml
apps/linux-gnome/src/main.rs
apps/linux-gnome/resources/index.html
```

**Cargo.toml dependencies:**
```toml
[package]
name = "pelta-linux-gnome"
version = "0.1.52"  # Match Tauri version
edition = "2021"

[dependencies]
gtk4 = "0.11"      # Compatible with webkit6 0.6.x (requires gtk4 ^0.11)
webkit6 = "0.6"    # WebKitGTK 6.0 bindings
# Optional: libadwaita = "0.7" for AdwApplication
```

**Important:** Verify compatible versions at implementation time by checking:
- https://crates.io/crates/webkit6 (check dependencies tab for required gtk4/gio/glib versions)
- `webkit6` 0.6.x currently requires `gtk4 ^0.11`, `gio ^0.22`, `glib ^0.22`
- Do not hard-lock to outdated versions; always check current requirements

**main.rs skeleton:**
```rust
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow};
use webkit6::WebView;

const APP_ID: &str = "com.pelta.ComicReader";

fn main() {
    let app = Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Pelta Comic Reader")
            .default_width(1100)
            .default_height(800)
            .build();

        let webview = WebView::new();
        webview.load_uri("file:///app/share/pelta/index.html"); // Flatpak path
        window.set_child(Some(&webview));
        window.present();
    });

    app.run();
}
```

**index.html (test file):**
```html
<!DOCTYPE html>
<html>
<head><title>Pelta Test</title></head>
<body><h1>Hello from WebKitGTK 6.0!</h1></body>
</html>
```

**Build command:**
```bash
cd apps/linux-gnome
cargo build --release
./target/release/pelta-linux-gnome
```

**Done when:**
- [ ] Window opens showing "Hello from WebKitGTK 6.0!"
- [ ] Window resizable, closes cleanly
- [ ] No GTK/WebKit runtime errors in console

**Risks:**
- Missing system dependencies for local build (need `libgtk-4-dev`, `libwebkitgtk-6.0-dev`)
- WebKitGTK 6.0 not available on older distros (Flatpak solves this)
- File path assumptions break in different environments (Flatpak paths differ from local)

**Mitigation:**
- Document required system packages in README
- Test on Ubuntu 22.04 / Fedora 39 / Arch
- Use relative paths or environment variables for resource location

---

### Phase 2: Embed Web App

**Goal:** Load the actual `apps/web` reader UI in WebView.

**Tasks:**
1. Build `apps/web` into static bundle (`bun run build` → `apps/web/dist/`)
2. Copy `dist/` into `apps/linux-gnome/resources/web/`
3. Update WebView to load `resources/web/index.html`
4. Handle asset paths (CSS, JS, icons)

**Files to touch:**
- `apps/linux-gnome/Cargo.toml` — add `resources/` to package
- `apps/linux-gnome/src/main.rs` — update `load_uri()` to bundled HTML
- `apps/linux-gnome/build.rs` — (optional) automate web app copy

**build.rs (optional automation):**
```rust
fn main() {
    println!("cargo:rerun-if-changed=../web/dist");
    
    // Copy apps/web/dist to resources/web
    let src = "../web/dist";
    let dst = "resources/web";
    std::fs::create_dir_all(dst).unwrap();
    // Use `fs_extra::dir::copy` or shell command
}
```

**WebView loading:**
```rust
// Option A: file:// URI (initial)
let base_path = env!("CARGO_MANIFEST_DIR");
let uri = format!("file://{}/resources/web/index.html", base_path);
webview.load_uri(&uri);

// Option B: Custom scheme (future)
webview.load_uri("pelta://app/index.html");
```

**Done when:**
- [ ] `apps/web/dist/` successfully copied into `resources/web/`
- [ ] WebView loads Pelta reader UI (sans functionality)
- [ ] CSS/JS assets load correctly (check DevTools if available)
- [ ] No console errors for missing assets

**Risks:**
- Asset path mismatches (relative vs absolute)
- CSP violations with `file://` scheme
- Missing Tauri-specific JS (may reference `window.__TAURI__`)

**Mitigation:**
- Use browser DevTools to inspect console errors
- Grep `apps/web/src` for `__TAURI__` references
- Implement bridge stubs early (Phase 3)

---

### Phase 3: Bridge + Core Features

**Goal:** Port Tauri commands to WebKit bridge, enable opening and reading comics.

**Tasks:**
1. Implement WebKit `UserContentManager` bridge
2. Port `comic.rs` and `downscale.rs` from `apps/tauri/src-tauri/src/`
3. Implement file picker (GTK4 FileChooserNative or ashpd portal)
4. Wire up comic open → page rendering flow
5. Update `apps/web` to detect Linux GNOME backend (if needed)

**Files to create/modify:**
- `apps/linux-gnome/src/bridge.rs` — WebKit message handler
- `apps/linux-gnome/src/comic.rs` — Port from Tauri
- `apps/linux-gnome/src/downscale.rs` — Port from Tauri
- `apps/linux-gnome/src/main.rs` — Connect bridge to WebView
- `apps/web/src/` — (optional) Detect `window.webkit` vs `window.__TAURI__`

**Cargo.toml additional dependencies:**
```toml
serde = { version = "1", features = ["derive"] }
serde_json = "1"
zip = "2"          # CBZ support
tar = "0.4"        # CBT support
unrar-ng = "0.3"   # CBR support
base64 = "0.22"    # Encode binary data for JS
image = "0.25"     # Downscaling (if used)
```

**Bridge implementation (bridge.rs):**
```rust
use serde::{Deserialize, Serialize};
use webkit6::prelude::*;

#[derive(Deserialize)]
struct Request {
    id: String,
    method: String,
    args: serde_json::Value,
}

#[derive(Serialize)]
struct Response {
    id: String,
    result: Result<serde_json::Value, String>,
}

pub fn setup_bridge(webview: &webkit6::WebView) {
    let manager = webview.user_content_manager().unwrap();
    manager.register_script_message_handler("pelta", None);
    
    manager.connect_script_message_received(None, {
        let webview = webview.clone();
        move |_, _, message| {
            let json = message.to_json().to_string();
            let request: Request = serde_json::from_str(&json).unwrap();
            
            let result = match request.method.as_str() {
                "open_comic" => handle_open_comic(request.args),
                "get_page" => handle_get_page(request.args),
                // ... other methods
                _ => Err(format!("Unknown method: {}", request.method)),
            };
            
            let response = Response { id: request.id, result };
            let js = format!("window.peltaBridgeCallback({})", serde_json::to_string(&response).unwrap());
            webview.evaluate_javascript(&js, None::<&gio::Cancellable>, |_| {});
        }
    });
}

fn handle_open_comic(args: serde_json::Value) -> Result<serde_json::Value, String> {
    let path: String = serde_json::from_value(args["path"].clone())?;
    // Call comic::open_path, return ComicInfo
    todo!()
}
```

**File picker (main.rs):**
```rust
use gtk4::FileChooserNative;

fn open_file_picker(window: &ApplicationWindow) -> Option<String> {
    let dialog = FileChooserNative::new(
        Some("Open Comic"),
        Some(window),
        gtk4::FileChooserAction::Open,
        Some("Open"),
        Some("Cancel"),
    );
    
    // Add filters for CBZ/CBR/CBT
    let filter = gtk4::FileFilter::new();
    filter.set_name(Some("Comic Archives"));
    filter.add_pattern("*.cbz");
    filter.add_pattern("*.cbr");
    filter.add_pattern("*.cbt");
    dialog.add_filter(&filter);
    
    if dialog.run() == gtk4::ResponseType::Accept {
        dialog.file()?.path()?.to_str().map(String::from)
    } else {
        None
    }
}
```

**Web app detection (apps/web/src/):**
```typescript
// Detect backend
const isTauri = typeof window !== 'undefined' && '__TAURI__' in window;
const isWebKit = typeof window !== 'undefined' && 'webkit' in window && 'messageHandlers' in window.webkit;

export const invoke = async (method: string, args: any) => {
  if (isTauri) {
    return window.__TAURI__.invoke(method, args);
  } else if (isWebKit) {
    return new Promise((resolve, reject) => {
      const id = crypto.randomUUID();
      window.peltaBridgeCallback = (response) => {
        if (response.id === id) {
          response.result ? resolve(response.result) : reject(response.result);
        }
      };
      window.webkit.messageHandlers.pelta.postMessage({ id, method, args });
    });
  } else {
    throw new Error('No backend bridge available');
  }
};
```

**Done when:**
- [ ] File picker opens and returns selected file path
- [ ] `open_comic` command opens CBZ/CBR/CBT archives
- [ ] `get_page` returns image bytes (base64 encoded)
- [ ] Web UI displays comic pages correctly
- [ ] Navigation works (next/previous page)
- [ ] Large files handle without crashes

**Risks:**
- RAR support issues (unrar-ng may need system unrar library)
- Base64 encoding overhead for large images
- Memory leaks in WebView with repeated page loads
- File permission denials in Flatpak sandbox

**Mitigation:**
- Test with RAR archives early (may need `--filesystem=xdg-documents:ro`)
- Profile memory usage with large comics (100+ pages)
- Use WebKit memory pressure API if needed
- Grant minimal filesystem access via portals

---

### Phase 4: Flatpak Packaging

**Goal:** Create a working Flatpak bundle that installs and runs.

**Tasks:**
1. Write Flatpak manifest (`com.pelta.ComicReader.yml`)
2. Generate offline Cargo sources with `flatpak-cargo-generator`
3. Create desktop entry and AppStream metadata
4. Build `.flatpak` bundle
5. Test local installation and runtime

**Files to create:**
```
apps/linux-gnome/packaging/com.pelta.ComicReader.yml
apps/linux-gnome/packaging/com.pelta.ComicReader.desktop
apps/linux-gnome/packaging/com.pelta.ComicReader.metainfo.xml
apps/linux-gnome/packaging/icons/*.png
apps/linux-gnome/packaging/cargo-sources.json  # Generated
```

**Flatpak manifest (com.pelta.ComicReader.yml):**
```yaml
app-id: com.pelta.ComicReader
runtime: org.gnome.Platform
runtime-version: '48'  # Check latest stable at docs.flatpak.org
sdk: org.gnome.Sdk
sdk-extensions:
  - org.freedesktop.Sdk.Extension.rust-stable

command: pelta-linux-gnome

finish-args:
  # Display
  - --socket=wayland
  - --socket=fallback-x11
  - --share=ipc
  - --device=dri

  # File access (prefer portal-only)
  # Uncomment if needed for ~/Documents access:
  # - --filesystem=xdg-documents:ro

modules:
  - name: pelta-linux-gnome
    buildsystem: simple
    build-options:
      append-path: /usr/lib/sdk/rust-stable/bin
      env:
        CARGO_HOME: /run/build/pelta-linux-gnome/cargo
    build-commands:
      - cargo --offline fetch --manifest-path Cargo.toml
      - cargo --offline build --release
      - install -Dm755 target/release/pelta-linux-gnome /app/bin/pelta-linux-gnome
      - install -Dm644 resources/web/* /app/share/pelta/ -t
      - install -Dm644 packaging/com.pelta.ComicReader.desktop /app/share/applications/com.pelta.ComicReader.desktop
      - install -Dm644 packaging/com.pelta.ComicReader.metainfo.xml /app/share/metainfo/com.pelta.ComicReader.metainfo.xml
      - install -Dm644 packaging/icons/128x128.png /app/share/icons/hicolor/128x128/apps/com.pelta.ComicReader.png
    sources:
      - type: dir
        path: ../linux-gnome
      - cargo-sources.json  # Generated offline sources
```

**Desktop entry (com.pelta.ComicReader.desktop):**
```desktop
[Desktop Entry]
Type=Application
Name=Pelta Comic Reader
Comment=Read CBZ, CBR, CBT comic archives
Icon=com.pelta.ComicReader
Exec=pelta-linux-gnome
Categories=Graphics;Viewer;
MimeType=application/x-cbz;application/x-cbr;application/x-cbt;application/zip;
Keywords=comic;manga;cbz;cbr;reader;
```

**AppStream metadata (com.pelta.ComicReader.metainfo.xml):**
```xml
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>com.pelta.ComicReader</id>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>MIT OR Apache-2.0</project_license>
  <name>Pelta Comic Reader</name>
  <summary>Read comic book archives offline</summary>
  <description>
    <p>
      Pelta is a fast, offline comic book reader for CBZ, CBR, and CBT archives.
      Read your comics locally without network access.
    </p>
  </description>
  <launchable type="desktop-id">com.pelta.ComicReader.desktop</launchable>
  <url type="homepage">https://github.com/leonardobetti/PeltaComicReader</url>
  <screenshots>
    <screenshot type="default">
      <image>https://raw.githubusercontent.com/leonardobetti/PeltaComicReader/main/screenshot.png</image>
    </screenshot>
  </screenshots>
  <releases>
    <release version="0.1.52" date="2026-09-12"/>
  </releases>
  <content_rating type="oars-1.1" />
</component>
```

**Generate Cargo sources (prerequisite):**
```bash
# Install flatpak-builder-tools
git clone https://github.com/flatpak/flatpak-builder-tools.git /tmp/flatpak-tools

# Generate cargo-sources.json from Cargo.lock
python3 /tmp/flatpak-tools/cargo/flatpak-cargo-generator.py \
  apps/linux-gnome/Cargo.lock \
  -o apps/linux-gnome/packaging/cargo-sources.json
```

**Build Flatpak locally:**
```bash
# Install Flatpak and GNOME runtime
flatpak install flathub org.gnome.Platform//48 org.gnome.Sdk//48 org.freedesktop.Sdk.Extension.rust-stable

# Build
cd apps/linux-gnome/packaging
flatpak-builder --user --install --force-clean \
  build-dir com.pelta.ComicReader.yml

# Run
flatpak run com.pelta.ComicReader
```

**Create distributable bundle:**
```bash
flatpak build-bundle ~/.local/share/flatpak/repo \
  pelta-comic-reader-0.1.52-x86_64.flatpak \
  com.pelta.ComicReader
```

**Done when:**
- [ ] Flatpak builds without errors
- [ ] Bundle installs with `flatpak install pelta-comic-reader-*.flatpak`
- [ ] App launches from application menu
- [ ] Icon appears in app grid
- [ ] File picker works (portal-based)
- [ ] Comics open and display correctly
- [ ] App uninstalls cleanly

**Risks:**
- Cargo offline sources out of sync with Cargo.lock (regenerate on every Rust dependency change)
- Runtime version mismatch (GNOME Platform 47 vs 48 vs 49)
- Missing `--device=dri` breaks WebKit rendering
- File portal access denied without `--filesystem` grant
- Icon not appearing (wrong path or size)

**Mitigation:**
- Automate cargo-sources.json generation in build script
- Pin to current stable GNOME Platform (48 as of 2026-09)
- Always include `--device=dri` for GPU access
- Test portal file picker thoroughly
- Provide multiple icon sizes (16, 32, 48, 64, 128, 256, 512)

---

### Phase 5: CI Pipeline (GitHub Actions)

**Goal:** Automate Flatpak builds on Git tags and upload to GitHub Releases.

**Tasks:**
1. Create `.github/workflows/release-linux-flatpak.yml`
2. Configure triggers (tag push `v*`, `workflow_dispatch`)
3. Set up Flatpak builder environment
4. Generate cargo sources in CI
5. Build and bundle Flatpak
6. Upload to GitHub Release
7. Disable AppImage job in `release.yml` (or split workflows)

**New workflow file (release-linux-flatpak.yml):**
```yaml
name: Release Linux Flatpak

on:
  push:
    tags:
      - 'v*'
  workflow_dispatch:

permissions:
  contents: write

jobs:
  build-flatpak:
    runs-on: ubuntu-22.04
    container:
      image: bilelmoussaoui/flatpak-github-actions:gnome-48
      options: --privileged
    
    steps:
      - name: Checkout
        uses: actions/checkout@v5

      - name: Install dependencies
        run: |
          dnf install -y python3-aiohttp python3-toml
          git clone https://github.com/flatpak/flatpak-builder-tools.git /tmp/flatpak-tools

      - name: Generate Cargo offline sources
        run: |
          python3 /tmp/flatpak-tools/cargo/flatpak-cargo-generator.py \
            apps/linux-gnome/Cargo.lock \
            -o apps/linux-gnome/packaging/cargo-sources.json

      - name: Build web app
        run: |
          curl -fsSL https://bun.sh/install | bash
          export PATH="$HOME/.bun/bin:$PATH"
          bun install --frozen-lockfile
          cd apps/web
          bun run build

      - name: Copy web dist to resources
        run: |
          mkdir -p apps/linux-gnome/resources/web
          cp -r apps/web/dist/* apps/linux-gnome/resources/web/

      - name: Build Flatpak
        uses: flatpak/flatpak-github-actions/flatpak-builder@v6
        with:
          bundle: pelta-comic-reader-${{ github.ref_name }}-x86_64.flatpak
          manifest-path: apps/linux-gnome/packaging/com.pelta.ComicReader.yml
          cache-key: flatpak-builder-${{ github.sha }}

      - name: Upload to Release
        uses: softprops/action-gh-release@v2
        if: startsWith(github.ref, 'refs/tags/')
        with:
          files: pelta-comic-reader-${{ github.ref_name }}-x86_64.flatpak
          draft: false
          prerelease: true
```

**Modify existing release.yml (deprecate AppImage):**
```yaml
# Option A: Disable Linux job entirely
jobs:
  publish:
    strategy:
      matrix:
        include:
          - platform: macos-latest
            args: --target aarch64-apple-darwin
          - platform: macos-latest
            args: --target x86_64-apple-darwin
          # REMOVED: ubuntu-22.04 AppImage job
          - platform: windows-latest
            args: ""

# Option B: Add condition to skip Linux
- platform: ubuntu-22.04
  args: --bundles appimage
  skip: true  # Skip this job

# Add condition in steps:
- name: Build and upload release assets
  if: matrix.skip != true
  uses: tauri-apps/tauri-action@v1
```

**Done when:**
- [ ] Workflow triggers on `v*` tags
- [ ] Flatpak builds successfully in CI
- [ ] `.flatpak` bundle uploaded to GitHub Release
- [ ] macOS/Windows jobs in `release.yml` still work
- [ ] AppImage job skipped or removed
- [ ] Release notes mention Flatpak for Linux

**Risks:**
- CI container lacks required tools (flatpak-builder, rust, python3)
- Cargo source generation fails (network issues, crates.io down)
- Build timeout (Flatpak first build is slow, ~15-30 min)
- Cache invalidation (need to cache Flatpak build-dir and cargo registry)
- Simultaneous macOS/Windows release conflicts

**Mitigation:**
- Use pre-built Flatpak CI containers (`bilelmoussaoui/flatpak-github-actions`)
- Cache `~/.cargo` and flatpak build-dir
- Set workflow timeout to 60 minutes
- Split workflows entirely (release-flatpak.yml + release-tauri.yml)
- Test workflow with `workflow_dispatch` before tagging

---

### Phase 6: Optional Native Packages (.deb / .rpm)

**Goal:** Provide native distribution packages for users who can't/won't use Flatpak.

**Note:** Only pursue this AFTER Flatpak is stable and shipping. Native packages are NOT required for Phase 1–5 completion.

**Tasks:**
1. Create Debian packaging (`debian/` directory)
2. Create RPM spec file (`.spec`)
3. Document build dependencies per distro
4. Add CI jobs for deb/rpm builds (optional)

**Debian packaging structure:**
```
apps/linux-gnome/debian/
├── control         # Package metadata, dependencies
├── rules           # Build instructions (dh_make)
├── changelog       # Version history
├── copyright       # License info
└── pelta-linux-gnome.install  # File installation paths
```

**debian/control:**
```
Source: pelta-linux-gnome
Section: graphics
Priority: optional
Maintainer: Leonardo Betti <email@example.com>
Build-Depends: debhelper (>= 13),
               cargo,
               libgtk-4-dev,
               libwebkitgtk-6.0-dev,
               libsoup-3.0-dev
Standards-Version: 4.6.0

Package: pelta-linux-gnome
Architecture: any
Depends: ${shlibs:Depends}, ${misc:Depends},
         libgtk-4-1,
         libwebkitgtk-6.0-4
Description: Offline comic book reader
 Pelta reads CBZ, CBR, and CBT archives locally.
```

**RPM spec file (pelta-linux-gnome.spec):**
```spec
Name:           pelta-linux-gnome
Version:        0.1.52
Release:        1%{?dist}
Summary:        Offline comic book reader
License:        MIT OR Apache-2.0
URL:            https://github.com/leonardobetti/PeltaComicReader

BuildRequires:  cargo
BuildRequires:  gtk4-devel
BuildRequires:  webkitgtk6.0-devel
Requires:       gtk4
Requires:       webkitgtk6.0

%description
Pelta reads CBZ, CBR, and CBT archives locally without network.

%build
cargo build --release

%install
install -Dm755 target/release/pelta-linux-gnome %{buildroot}/usr/bin/pelta-linux-gnome

%files
/usr/bin/pelta-linux-gnome
```

**CI job (optional):**
```yaml
jobs:
  build-deb:
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v5
      - name: Install build deps
        run: sudo apt-get install -y debhelper cargo libgtk-4-dev libwebkitgtk-6.0-dev
      - name: Build deb
        run: |
          cd apps/linux-gnome
          dpkg-buildpackage -us -uc
      - name: Upload
        uses: actions/upload-artifact@v4
        with:
          name: pelta-linux-gnome.deb
          path: ../*.deb
```

**Done when (optional):**
- [ ] `.deb` installs on Ubuntu 24.04+
- [ ] `.rpm` installs on Fedora 39+
- [ ] Dependencies correctly pulled
- [ ] Desktop entry appears after install
- [ ] App launches and works

**Risks:**
- WebKitGTK 6.0 not available on older distros (Ubuntu < 24.04)
- Dependency hell (different package names per distro)
- Maintenance burden (multiple packaging formats)

**Mitigation:**
- Clearly document minimum distro versions
- Recommend Flatpak as primary distribution
- Only maintain native packages if user demand justifies effort

---

## 4. Distro Dependency Matrix

For users building from source or installing native packages (NOT needed for Flatpak users).

### Build Dependencies

| Distro | GTK4 dev | WebKitGTK 6.0 dev | libsoup 3 dev | Notes |
|--------|----------|-------------------|---------------|-------|
| **Ubuntu 24.04+** | `libgtk-4-dev` | `libwebkitgtk-6.0-dev` | `libsoup-3.0-dev` | WebKitGTK 6.0 available since 24.04 |
| **Ubuntu 22.04** | `libgtk-4-dev` | ❌ NOT AVAILABLE | — | Must use Flatpak or upgrade distro |
| **Debian 13 (Trixie)** | `libgtk-4-dev` | `libwebkitgtk-6.0-dev` | `libsoup-3.0-dev` | Testing/unstable |
| **Debian 12 (Bookworm)** | `libgtk-4-dev` | ❌ NOT AVAILABLE | — | Must use Flatpak or backports |
| **Fedora 39+** | `gtk4-devel` | `webkitgtk6.0-devel` | `libsoup3-devel` | Available in repos |
| **Arch Linux** | `gtk4` | `webkitgtk-6.0` | `libsoup3` | Rolling release, latest |
| **openSUSE Tumbleweed** | `gtk4-devel` | `webkitgtk-6_0-devel` | `libsoup-3_0-devel` | Rolling release |

### Runtime Dependencies

| Distro | GTK4 runtime | WebKitGTK 6.0 runtime |
|--------|--------------|------------------------|
| **Ubuntu 24.04+** | `libgtk-4-1` | `libwebkitgtk-6.0-4` |
| **Fedora 39+** | `gtk4` | `webkitgtk6.0` |
| **Arch Linux** | `gtk4` | `webkitgtk-6.0` |

### Key Takeaways

- **Flatpak avoids this matrix entirely** — users install one bundle, runtime included.
- **WebKitGTK 6.0 is cutting-edge** — only available on recent distros (2024+).
- **For older distros:** Flatpak is the ONLY option (or upgrade distro).
- **pkg-config names:** Always `gtk4` and `webkitgtk-6.0` regardless of distro.

---

## 5. GitHub Actions Design

### 5.1 New Workflow: `release-linux-flatpak.yml`

**Purpose:** Build and release Flatpak bundles for Linux.

**Triggers:**
- Tag push: `v*` (e.g., `v0.1.52`)
- Manual: `workflow_dispatch`

**Runner:** `ubuntu-22.04` with Flatpak container (`bilelmoussaoui/flatpak-github-actions:gnome-48`)

**Steps:**
1. Checkout repository
2. Install Python dependencies for `flatpak-cargo-generator`
3. Generate `cargo-sources.json` from `Cargo.lock`
4. Build web app (`bun run build`)
5. Copy web dist to `resources/web/`
6. Run `flatpak-builder` with GNOME 48 runtime
7. Create `.flatpak` bundle with `flatpak build-bundle`
8. Upload bundle to GitHub Release

**Caching strategy:**
- **Cache key:** `flatpak-builder-${{ hashFiles('apps/linux-gnome/Cargo.lock') }}`
- **Cache paths:**
  - `.flatpak-builder/cache` (Flatpak build cache)
  - `~/.cargo/registry` (Rust crate registry)
  - `~/.cargo/git` (Rust git dependencies)
- **Benefits:** 2nd+ builds ~5-10 min (vs 20-30 min cold)

**Timeout:** 60 minutes (first build is slow)

**Artifacts:**
- `pelta-comic-reader-v0.1.52-x86_64.flatpak` (attached to GitHub Release)

**Failure modes:**
- Cargo source generation fails → Check network, crates.io status
- Flatpak build OOM → Increase runner memory (GitHub-hosted has 7GB)
- Runtime not found → Verify `org.gnome.Platform//48` exists on Flathub

### 5.2 Modify Existing: `release.yml`

**Option A: Disable Linux AppImage job**

Remove the ubuntu-22.04 matrix entry:
```yaml
matrix:
  include:
    - platform: macos-latest
      args: --target aarch64-apple-darwin
    - platform: macos-latest
      args: --target x86_64-apple-darwin
    # REMOVED:
    # - platform: ubuntu-22.04
    #   args: --bundles appimage
    - platform: windows-latest
      args: ""
```

**Option B: Conditional skip**

Add a `skip` flag and gate steps:
```yaml
- platform: ubuntu-22.04
  args: --bundles appimage
  skip: true

# In steps:
- name: Build and upload release assets
  if: matrix.skip != true
  uses: tauri-apps/tauri-action@v1
```

**Recommendation:** Use Option A (remove job entirely) once Flatpak is stable. Simpler and clearer.

**Release notes update:**
```markdown
## v0.1.52

**Linux:** Now distributed as Flatpak (recommended). AppImage deprecated.
**macOS/Windows:** No changes, continue using existing builds.
**Android:** No changes, APK unchanged.

### Downloads
- **Linux:** `pelta-comic-reader-v0.1.52-x86_64.flatpak`
- **macOS (ARM):** `Pelta-Comic-Reader_aarch64.dmg`
- **macOS (Intel):** `Pelta-Comic-Reader_x64.dmg`
- **Windows:** `Pelta-Comic-Reader_x64.msi`
```

### 5.3 Workflow Separation (Alternative)

**If conflicts arise**, split into three workflows:

1. `release-macos.yml` — macOS only
2. `release-windows.yml` — Windows only
3. `release-linux-flatpak.yml` — Linux Flatpak only

**Benefits:**
- Clearer logs per platform
- Independent failure isolation
- Different trigger conditions (e.g., Flatpak on `linux-*` tags)

**Drawbacks:**
- More YAML to maintain
- Need to coordinate releases across workflows

**Decision:** Start with single `release.yml` + `release-linux-flatpak.yml` (two workflows). Split further only if problems occur.

---

## 6. Audit Checklist & Deploy Pitfalls

### 6.1 Security Audit

- [ ] **Sandbox permissions minimal:** No `--filesystem=host`, prefer portals
- [ ] **No hardcoded secrets:** API keys, tokens, passwords
- [ ] **CSP configured:** Content Security Policy for WebView (once on `pelta://` scheme)
- [ ] **File validation:** Reject malicious archives (zip bombs, path traversal)
- [ ] **Memory safety:** No unsafe Rust without justification
- [ ] **Dependencies audited:** Run `cargo audit` on release

### 6.2 GPU / Display Issues

- [ ] **`--device=dri` present:** Required for WebKit GPU acceleration
- [ ] **`--socket=wayland` present:** Primary display socket
- [ ] **`--socket=fallback-x11` present:** Compatibility for X11-only systems
- [ ] **`--share=ipc` present:** Required for X11 shared memory
- [ ] **HiDPI tested:** App scales correctly on 2x/3x displays
- [ ] **Wayland fractional scaling:** Test on GNOME 45+ with 150% / 175% scale

### 6.3 Offline Build Issues

- [ ] **`cargo-sources.json` up to date:** Regenerated after every `Cargo.lock` change
- [ ] **Network disabled in CI build:** Flatpak build should NOT hit network
- [ ] **Cargo offline flag used:** `cargo --offline build`
- [ ] **Pre-fetched all sources:** All crates from crates.io included in JSON

### 6.4 Runtime / Version Pitfalls

- [ ] **Runtime pin stable:** Use `org.gnome.Platform//48` (or latest stable, not `master`)
- [ ] **SDK version matches runtime:** Both 48, not mixed 47/48
- [ ] **Rust toolchain compatible:** Rust 1.70+ required for `gtk4` / `webkit6` crates
- [ ] **Flatpak version compatibility:** Test on Flatpak 1.14+ (older versions may lack features)

### 6.5 File Permissions

- [ ] **Portal file picker working:** Opens native file chooser
- [ ] **No filesystem grant unless required:** Start without `--filesystem`, add only if needed
- [ ] **Document expected behavior:** User must manually select comic files (no auto-discovery)
- [ ] **Test without `/home` access:** Ensure portal grants work

### 6.6 Installation & Uninstallation

- [ ] **Bundle installs cleanly:** `flatpak install --user pelta-comic-reader.flatpak`
- [ ] **Icon appears in app menu:** Check GNOME Shell / KDE Plasma
- [ ] **Desktop entry functional:** Launches from menu, not just CLI
- [ ] **Uninstall removes all files:** `flatpak uninstall com.pelta.ComicReader` leaves no remnants
- [ ] **User data preserved:** Don't delete user comics or settings on uninstall

### 6.7 CI / Release Issues

- [ ] **Separate Flatpak from Tauri releases:** Don't upload Linux .flatpak to same job as .app/.msi
- [ ] **Version sync across manifests:** `Cargo.toml`, Flatpak YAML, AppStream XML all match
- [ ] **Release notes mention Flatpak:** Users know AppImage is deprecated
- [ ] **GitHub Release asset naming consistent:** `pelta-comic-reader-v0.1.52-x86_64.flatpak`

### 6.8 Testing Checklist

See **Section 7** below for full test matrix.

---

## 7. Testing Parameters

### 7.1 Local Testing (Development)

**Command:**
```bash
# Build and install locally
cd apps/linux-gnome/packaging
flatpak-builder --user --install --force-clean \
  build-dir com.pelta.ComicReader.yml

# Run
flatpak run com.pelta.ComicReader

# Logs
flatpak run --command=sh com.pelta.ComicReader
journalctl --user -f | grep pelta
```

**Test environments:**
| Environment | Purpose | Notes |
|-------------|---------|-------|
| **GNOME 45+ on Wayland** | Primary target | Ubuntu 24.04, Fedora 39+ |
| **KDE Plasma 6 on Wayland** | Secondary target | Test portal compatibility |
| **GNOME on X11 (fallback)** | Legacy support | Test `--socket=fallback-x11` |
| **HiDPI (2x, 3x)** | Scaling | 4K/5K displays, 150%/200% scale |
| **Low-memory VM** | Performance | 2GB RAM, test memory pressure |

### 7.2 Smoke Test Cases

| Test | Steps | Expected | Status |
|------|-------|----------|--------|
| **Install** | `flatpak install --user pelta.flatpak` | Success, no errors | ⬜️ |
| **Launch from menu** | Click icon in app grid | Window opens | ⬜️ |
| **Open CBZ** | File → Open → select `.cbz` | Comic loads, first page visible | ⬜️ |
| **Open CBR** | File → Open → select `.cbr` | Comic loads (RAR support) | ⬜️ |
| **Open CBT** | File → Open → select `.cbt` | Comic loads (tar support) | ⬜️ |
| **Navigate pages** | Next/previous buttons | Pages change smoothly | ⬜️ |
| **Large file (500 pages)** | Open big comic | No crash, reasonable load time | ⬜️ |
| **Keyboard shortcuts** | Arrow keys, spacebar | Navigation works | ⬜️ |
| **Close comic** | File → Close | Returns to empty state | ⬜️ |
| **Quit app** | Ctrl+Q or close window | Exits cleanly, no zombie processes | ⬜️ |
| **Uninstall** | `flatpak uninstall com.pelta.ComicReader` | Removes cleanly | ⬜️ |

### 7.3 CI Testing

**Automated checks in GitHub Actions:**

```yaml
- name: Smoke test Flatpak
  run: |
    flatpak install -y --user pelta-comic-reader.flatpak
    
    # Check installation
    flatpak list --app | grep com.pelta.ComicReader
    
    # Check files
    test -f ~/.local/share/flatpak/app/com.pelta.ComicReader/current/active/files/bin/pelta-linux-gnome
    
    # Check desktop entry
    test -f ~/.local/share/flatpak/exports/share/applications/com.pelta.ComicReader.desktop
    
    # Check bundle size (should be < 100MB)
    SIZE=$(stat -c%s pelta-comic-reader.flatpak)
    if [ $SIZE -gt 104857600 ]; then
      echo "Bundle too large: $SIZE bytes"
      exit 1
    fi
```

**Optional: Runtime test with Xvfb (headless):**
```yaml
- name: Test launch (headless)
  run: |
    sudo apt-get install -y xvfb
    xvfb-run flatpak run com.pelta.ComicReader --help
```

### 7.4 Regression Testing (Platform Compatibility)

**Goal:** Ensure other platforms (macOS/Windows/Android) remain functional.

**Tests:**
- [ ] **macOS Tauri build:** `apps/tauri` builds and runs on macOS
- [ ] **Windows Tauri build:** `apps/tauri` builds and runs on Windows
- [ ] **Capacitor Android:** `apps/capacitor` builds APK, installs on Android
- [ ] **Web app compatibility:** `apps/web` works with both Tauri and WebKit bridges

**CI matrix (existing `release.yml` must pass):**
```yaml
matrix:
  include:
    - platform: macos-latest
    - platform: windows-latest
# Ensure these still succeed after Linux changes
```

### 7.5 Performance Benchmarks

| Metric | Target | Measurement |
|--------|--------|-------------|
| **Cold start** | < 2 seconds | Time from launch to window visible |
| **Comic open (CBZ, 100 pages)** | < 1 second | Time from file select to first page render |
| **Page navigation** | < 100ms | Time from next/prev click to page display |
| **Memory usage (idle)** | < 150MB | RSS after opening one comic |
| **Memory usage (large comic)** | < 500MB | RSS with 1000-page comic open |
| **Bundle size** | < 50MB | Size of `.flatpak` file |

**Profiling tools:**
- `ps aux | grep pelta` — Memory usage
- `time flatpak run com.pelta.ComicReader` — Startup time
- GNOME System Monitor — Ongoing resource usage

---

## 8. Modularity & Shared Components

### 8.1 Shared Web Frontend

**Location:** `apps/web/`

**Build output:** `apps/web/dist/` (static HTML/CSS/JS)

**Consumers:**
- `apps/tauri` (macOS/Windows) — via Tauri bundler
- `apps/linux-gnome` (Linux) — copied to `resources/web/`
- `apps/capacitor` (Android) — via Capacitor www folder

**Contract:**
- Must work with multiple backend bridges (`__TAURI__` vs `webkit.messageHandlers`)
- Must be fully static (no server-side rendering)
- Must bundle all assets (icons, fonts, styles) relative to `index.html`

**Maintenance:**
- Changes to `apps/web` affect all platforms
- Test on all backends before merging
- Keep bridge interfaces consistent

### 8.2 Thin Native Shells

**apps/tauri/** (macOS/Windows):
- Tauri webview + Rust backend
- Commands: `open_comic`, `get_page`, etc.
- Platform-specific APIs (notifications, menu bar)

**apps/linux-gnome/** (Linux):
- GTK4 + WebKitGTK6 + Rust backend
- Same commands as Tauri (ported)
- GNOME-specific integration (portals, Wayland)

**apps/capacitor/** (Android):
- Capacitor webview + plugins
- Local file access, no cloud sync
- Android-specific permissions (storage)

**Contract between shells:**
- All implement same core commands (see Bridge Protocol below)
- All load same `apps/web` frontend
- Platform differences isolated to shell code

### 8.3 Bridge Protocol Contract

Define a stable interface that all backends implement.

**Protocol document (optional, place in `docs/BRIDGE_PROTOCOL.md`):**

| Method | Arguments | Returns | Description |
|--------|-----------|---------|-------------|
| `open_comic` | `{ path: string }` | `{ title: string, pageCount: number }` | Open comic archive |
| `get_page` | `{ index: number }` | `{ bytes: string (base64) }` | Get single page image |
| `get_pages` | `{ indices: number[] }` | `{ pages: [{ index: number, bytes: string }] }` | Batch get pages |
| `close_comic` | `{}` | `{}` | Close current comic |
| `read_file_bytes` | `{ path: string }` | `{ bytes: string (base64) }` | Read arbitrary file |
| `pick_file` | `{}` | `{ path: string \| null }` | Open file picker |

**Versioning:**
- Bridge protocol version: `1.0.0`
- Add version field to all requests: `{ version: "1.0.0", method: "open_comic", ... }`
- Future: increment version on breaking changes, maintain backward compatibility

**Error handling:**
- All methods return `{ success: boolean, result?: any, error?: string }`
- Errors include human-readable messages (display to user)

---

## 9. Authoritative References

### 9.1 Flatpak Documentation
- **Official Docs:** https://docs.flatpak.org/
- **First Build Tutorial:** https://docs.flatpak.org/en/latest/first-build.html
- **Manifest Format:** https://docs.flatpak.org/en/latest/manifests.html
- **Flatpak Builder:** https://docs.flatpak.org/en/latest/flatpak-builder.html
- **Sandbox Permissions:** https://docs.flatpak.org/en/latest/sandbox-permissions.html

### 9.2 GTK & WebKit
- **GTK 4 Docs:** https://docs.gtk.org/gtk4/
- **GTK Rust Bindings:** https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/
- **WebKitGTK:** https://webkitgtk.org/
- **WebKitGTK 6.0 API:** https://webkitgtk.org/reference/webkit2gtk/stable/

### 9.3 Rust WebKit6 Bindings
- **Crate:** https://crates.io/crates/webkit6
- **Docs:** https://world.pages.gitlab.gnome.org/Rust/webkit6-rs/stable/latest/docs/webkit6
- **Source:** https://gitlab.gnome.org/World/Rust/webkit6-rs

### 9.4 Flatpak Build Tools
- **Cargo Generator:** https://github.com/flatpak/flatpak-builder-tools/blob/master/cargo/README.md
- **Flatpak Builder Tools:** https://github.com/flatpak/flatpak-builder-tools

### 9.5 Portals (File Picker, etc.)
- **XDG Portals:** https://flatpak.github.io/xdg-desktop-portal/
- **ashpd Rust Crate:** https://crates.io/crates/ashpd (portal client library)
- **FileChooser Portal:** https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.FileChooser

### 9.6 GNOME Platform
- **Runtime Versions:** https://docs.flatpak.org/en/latest/available-runtimes.html
- **GNOME Release Schedule:** https://wiki.gnome.org/Schedule
- **Current Stable (2026-09):** GNOME 48 (verify at release time)

### 9.7 Pelta Repository
- **Main Repo:** https://github.com/leonardobetti/PeltaComicReader
- **Tauri Config:** `apps/tauri/src-tauri/tauri.conf.json`
- **Existing Workflows:** `.github/workflows/release.yml`

---

## 10. Phased Acceptance Criteria

### Phase 0 (Audit)
✅ **Complete** when:
- Tauri command surface documented (5 commands)
- Web build process understood
- File permission requirements identified
- WASM dependencies confirmed (none expected)

### Phase 1 (Skeleton)
✅ **Complete** when:
- `pelta-linux-gnome` binary builds locally
- Window opens with "Hello WebKit" HTML
- No runtime errors

### Phase 2 (Embed Web App)
✅ **Complete** when:
- Pelta web UI loads in WebView
- CSS/JS/assets render correctly
- UI visible but non-functional (no backend)

### Phase 3 (Bridge + Features)
✅ **Complete** when:
- File picker opens and returns path
- CBZ/CBR/CBT comics open
- Pages display in web UI
- Navigation works (next/previous)
- Memory stable with large comics

### Phase 4 (Flatpak)
✅ **Complete** when:
- `.flatpak` bundle builds locally
- Bundle installs and runs via Flatpak
- Icon appears in app menu
- File picker works (portal-based)
- Comics read correctly in sandbox

### Phase 5 (CI)
✅ **Complete** when:
- GitHub Actions builds Flatpak on tag push
- `.flatpak` uploaded to GitHub Release
- macOS/Windows CI still passes
- AppImage job disabled

### Phase 6 (Optional Native Packages)
✅ **Complete** when:
- `.deb` installs on Ubuntu 24.04+
- `.rpm` installs on Fedora 39+
- (Only if user demand justifies effort)

---

## 11. Implementation Timeline Estimate

**Note:** Cursor will execute this tomorrow. Estimates are for planning context, not calendar deadlines.

| Phase | Complexity | Estimated Steps | Dependencies |
|-------|------------|-----------------|--------------|
| 0 — Audit | Low | 10 | None |
| 1 — Skeleton | Low | 20 | Phase 0 |
| 2 — Embed Web | Medium | 30 | Phase 1 |
| 3 — Bridge + Features | High | 100 | Phase 2 |
| 4 — Flatpak | High | 80 | Phase 3 |
| 5 — CI | Medium | 40 | Phase 4 |
| 6 — Native Packages | Medium | 60 | Phase 5 (optional) |

**Critical path:** Phase 0 → 1 → 2 → 3 → 4 → 5 (Phases 1-5 required for Flatpak release)

**Blockers to watch:**
- Phase 3: RAR support (unrar-ng may need system library)
- Phase 4: Cargo source generation errors (network issues, crates.io)
- Phase 5: CI timeout (first Flatpak build is slow)

---

## 12. Migration Strategy

### 12.1 For End Users

**Current state (before this plan):**
- Linux users download AppImage from GitHub Releases
- AppImage crashes on Wayland with SIGSEGV

**Transition:**
1. Release v0.1.52 with BOTH AppImage and Flatpak (mark AppImage deprecated)
2. Update release notes: "Linux users should migrate to Flatpak"
3. Next release (v0.1.53+): Ship ONLY Flatpak for Linux

**User communication:**
```
## Linux Distribution Change

**Action required:** Linux users should switch to Flatpak.

**Why?** AppImage builds crash on Wayland systems. Flatpak is the new official Linux distribution.

**How to install:**
1. Download `pelta-comic-reader-v0.1.52-x86_64.flatpak`
2. Run: `flatpak install pelta-comic-reader-v0.1.52-x86_64.flatpak`
3. Launch from your app menu

**Uninstall old AppImage:**
Delete the `.AppImage` file; no further action needed.

**Questions?** See docs/LINUX_INSTALL.md
```

### 12.2 For Developers

**Current workflow:**
- `git clone` → `bun install` → `cd apps/tauri` → `bun run tauri dev`

**New workflow (Linux):**
- `git clone` → `bun install` → `cd apps/linux-gnome` → `cargo run` (local build)
- For Flatpak testing: `cd packaging` → `flatpak-builder ...`

**No breaking changes for:**
- macOS/Windows developers (continue using `apps/tauri`)
- Web developers (continue editing `apps/web`)
- Android developers (continue using `apps/capacitor`)

---

## 13. Risk Mitigation Summary

| Risk | Impact | Probability | Mitigation |
|------|--------|-------------|------------|
| **WebKitGTK6 not available on CI** | Blocker | Low | Use Flatpak CI container (pre-installed) |
| **Cargo offline sources out of sync** | Build failure | Medium | Automate generation in CI; validate on every commit |
| **RAR support broken in Flatpak** | Feature loss | Medium | Test CBR early; may need `--filesystem` grant for libunrar |
| **Wayland-specific crashes** | Blocker | Low | This is WHY we're using official GNOME stack |
| **CI timeout (30+ min builds)** | CI failure | High | Cache `~/.cargo` and Flatpak build-dir; set 60min timeout |
| **Users confused by Flatpak vs AppImage** | Support burden | Medium | Clear release notes; provide install docs |
| **Memory leaks in WebView** | Stability | Low | Profile with large comics; use WebKit memory APIs if needed |
| **Portal file picker denies access** | Feature loss | Low | Document expected behavior; user must grant access |
| **Version drift (Flatpak manifest vs Cargo.toml)** | Build mismatch | Medium | Automate version sync in build script |

---

## 14. Post-Launch Checklist

After shipping first Flatpak release:

- [ ] Monitor GitHub Issues for Linux crash reports
- [ ] Update README with Flatpak installation instructions
- [ ] Add `docs/LINUX_INSTALL.md` with detailed Flatpak guide
- [ ] Submit to Flathub (requires separate PR to flathub/flathub repo)
- [ ] Announce on Reddit, Twitter, etc. ("Pelta now on Flatpak!")
- [ ] Deprecate AppImage in all docs
- [ ] Archive AppImage build artifacts (keep for historical reference)

**Flathub submission (future):**
1. Fork https://github.com/flathub/flathub
2. Add `com.pelta.ComicReader.yml` manifest
3. Submit PR with screenshots, metadata
4. Wait for review (usually 1-2 weeks)
5. Once merged, users can `flatpak install flathub com.pelta.ComicReader`

---

## 15. Open Questions & Future Work

### Open Questions
1. **Libadwaita?** Should we use `libadwaita` for native GNOME styling, or keep custom web UI?
   - **Recommendation:** Keep custom web UI (consistency across platforms). Libadwaita only for About dialog if needed.

2. **Custom URI scheme?** Start with `file://` or implement `pelta://` immediately?
   - **Recommendation:** `file://` for Phase 2, `pelta://` in Phase 3 (better security).

3. **Translations?** Support for non-English UI?
   - **Status:** Not in scope for initial Flatpak release. Future work.

4. **Dark mode?** GTK dark theme support?
   - **Status:** WebView should inherit system theme automatically. Test on GNOME 45+.

### Future Work (Post-Launch)
- [ ] Flathub submission (make Pelta discoverable in GNOME Software)
- [ ] PDF support (currently only CBZ/CBR/CBT)
- [ ] Bookmarks / reading progress sync (local storage)
- [ ] Thumbnail grid view (currently single-page reader)
- [ ] Translations (i18n)
- [ ] Accessibility improvements (screen reader support)
- [ ] Optional: Snap package (Ubuntu Software alternative to Flatpak)

---

## 16. Summary & Next Steps

### What This Plan Delivers
1. **Comprehensive roadmap** for Linux GNOME GTK4 + WebKitGTK6 + Flatpak migration
2. **Phased implementation guide** (6 phases, Cursor-executable)
3. **CI/CD pipeline design** (GitHub Actions for Flatpak builds)
4. **Security & testing checklists** (sandboxing, portals, regression tests)
5. **Distro dependency matrix** (native package build requirements)
6. **Bridge protocol specification** (Tauri command porting guide)

### Tomorrow's Cursor Execution Plan
1. **Read this PLAN.md fully**
2. **Execute Phase 0** (audit existing Tauri commands)
3. **Execute Phase 1** (GTK4 + WebKit6 skeleton)
4. **Execute Phase 2** (embed web app)
5. **Execute Phase 3** (bridge + comic reading)
6. **Execute Phase 4** (Flatpak packaging)
7. **Execute Phase 5** (CI pipeline)
8. **Test locally** (smoke tests from Section 7)
9. **Commit & push** (create PR)

### Success Criteria
✅ **This PR is successful when:**
- `apps/linux-gnome/PLAN.md` exists (this document)
- `apps/linux-gnome/README.md` points to PLAN.md
- Minimal scaffolding present (Cargo.toml, packaging/, stub workflow)
- No broken CI on default branch
- PR open with clear title/body

🚀 **Future release is successful when:**
- `.flatpak` bundle builds and installs
- Comics open and read correctly
- Flatpak ships on GitHub Releases for Linux
- macOS/Windows/Android unchanged

---

**End of Plan** — Ready for Cursor execution tomorrow. 🎯
