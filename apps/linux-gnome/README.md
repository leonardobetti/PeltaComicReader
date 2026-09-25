# Pelta Comic Reader — Linux GNOME (Flatpak)

**Status:** Shipped (Phase 5 complete)  
**Author:** Leonardo Betti  
**App ID:** `com.pelta.ComicReader`  
**Distribution:** Flatpak only (Tauri AppImage for Linux is **removed**)

Linux edition of Pelta: a thin **GTK 4 + WebKitGTK 6** shell that embeds the same `apps/web` reader used by Capacitor and the browser. macOS/Windows stay on Tauri; Android stays on Capacitor.

This document is the agent/maintainer guide: how the stack is wired, which templates we follow, security notes, and how to keep it updated.

---

## Why this exists

Tauri AppImage on Linux repeatedly crashed on modern Wayland/GNOME (WebKit / libwayland bundling issues). The durable path is the official GNOME stack via Flatpak:

| Layer | Choice |
|-------|--------|
| Runtime | `org.gnome.Platform//50` |
| SDK | `org.gnome.Sdk//50` |
| Toolkit | GTK 4 (≥ 4.22 with `gnome_50` crate features) |
| GNOME styling | libadwaita 1.9 (`libadwaita` crate 0.9, `v1_9`; ships in `org.gnome.Platform//50`) |
| WebView | WebKitGTK 6.0 (`webkit6` crate) |
| Language | Rust 2021 (`rust-version = "1.92"`) |
| Build | **Meson + Cargo** (not Cargo-only Flatpak) |
| UI | Synced Vite build from `apps/web` |
| Display | **Wayland only** (no X11 / `fallback-x11`) |

Cairo enters as a **transitive** dependency of `gtk4` (`cairo-rs`). We do not call Cairo directly; MSRV bumps on `cairo-rs` are why the SDK must ship a recent `rustc` (GNOME 50 / Freedesktop 25.08 rust-stable ≈ 1.98).

---

## Architecture

```
apps/web/                    Shared reader (Vite + TS + JSZip + libarchive WASM + pdf.js)
     │ bun run build
     ▼
apps/linux-gnome/resources/web/   Synced by scripts/sync-web.mjs (gitignored)
     │
     ▼  Meson install → /app/share/pelta/web
apps/linux-gnome/src/main.rs      adw::ApplicationWindow (HeaderBar + WebView)
     │
     ▼  Custom URI scheme
pelta://localhost/index.html      Absolute /assets and /vendor paths work
```

**v1 bridge:** no native `comic.rs`. Archives/PDF run entirely in the WebView (same as Capacitor). Desktop injects:

```js
window.__PELTA_NO_FILE_CAP__ = true;
window.__PELTA_LINUX_GNOME__ = true;
```

so the 800 MiB browser/Capacitor file cap does not apply on Linux Flatpak.

---

## Templates and references

Canonical GNOME Rust app flow (followed here):

1. **[gtk-rust-template](https://gitlab.gnome.org/World/Rust/gtk-rust-template)** — Meson orchestrates Cargo; `data/` holds desktop/AppStream/icons; Flatpak uses `buildsystem: meson`.
2. **[flathub-infra/actions-images](https://github.com/flathub-infra/actions-images)** — CI image `ghcr.io/flathub-infra/flatpak-github-actions:gnome-50`.
3. **[flatpak/flatpak-github-actions](https://github.com/flatpak/flatpak-github-actions)** — `flatpak-builder@v6`.
4. **webkit6-rs** — create `UserContentManager` first, then `WebView::builder().user_content_manager(&manager)` (do not use the `Option` getter for registration).

Do **not** invent a Cargo-only Flatpak module that hand-installs `.desktop` / icons unless you have a strong reason; Meson is the GNOME-maintained pattern.

---

## Repo layout

```
apps/linux-gnome/
├── README.md                 # This file
├── PLAN.md                   # Historical phased plan (Phase 5 done)
├── Cargo.toml / Cargo.lock   # Binary crate pelta-linux-gnome
├── meson.build               # Project + Cargo env + subdirs
├── meson_options.txt         # profile=default|development
├── src/
│   ├── main.rs               # Shell + pelta:// scheme
│   └── meson.build           # cargo-build custom_target
├── data/
│   ├── com.pelta.ComicReader.desktop
│   ├── com.pelta.ComicReader.metainfo.xml
│   ├── icons/hicolor/…       # From apps/site/public/icon.svg
│   └── meson.build
├── packaging/
│   └── com.pelta.ComicReader.yml   # Flatpak manifest only
├── build-aux/
│   └── cargo-build.sh        # Meson helper: cargo build + copy binary
├── resources/
│   ├── index.html            # Fallback Hello page
│   └── web/                  # Synced Vite dist (gitignored)
└── scripts/
    ├── sync-web.mjs          # Build apps/web → resources/web
    └── generate-icons.mjs    # SVG → hicolor PNG + scalable
```

CI: `.github/workflows/release-linux-flatpak.yml`  
Artifact / release asset: `pelta-comic-reader-x86_64.flatpak`  
Rolling prerelease tag: `linux-flatpak-latest` (workflow_dispatch)

---

## Tech stack details

### Rust crates (`Cargo.toml`)

```toml
gtk4 = { version = "0.11", features = ["gnome_50"] }
webkit6 = { version = "0.6", features = ["v2_50"] }
adw = { package = "libadwaita", version = "0.9", features = ["v1_9"] }
gio = "0.22"
glib = "0.22"
```

**Critical:** `gtk::Accessible` (and related APIs used by `webkit6`) are behind GTK version features. Without `v4_10+` / `gnome_50`, `webkit6` fails to compile with `cannot find type Accessible in crate gtk`.

`libadwaita` is used only for GNOME look and cohesion: `adw::Application` (follows the system light/dark preference via `adw::StyleManager`), `adw::ApplicationWindow` and `adw::HeaderBar`. The reader UI itself stays in the web view. Keep its feature at or below the libadwaita version in the Flatpak runtime (GNOME 50 ships 1.9).

`gio` / `glib` are **direct** deps because `main.rs` uses `MemoryInputStream`, `Bytes::from_owned`, and `Error` for the URI scheme handler.

### `pelta://` custom scheme

Vite emits absolute paths (`/assets/…`, `/vendor/libarchive/…`). Loading `file:///…/index.html` resolves those to `file:///assets/…` (disk root) → unstyled HTML and dead JS.

Fix: register scheme `pelta` on `WebContext`, mark secure + CORS-enabled, serve files from `/app/share/pelta/web`, load `pelta://localhost/index.html`. Same idea as Capacitor’s `https://localhost`.

Use `glib::Bytes::from_owned(vec)` — **not** `Bytes::from(vec)` (`From<Vec<u8>>` is not implemented).

### Vite / web sync

- Source of truth: `apps/web` (default Vite `base: '/'` is fine under `pelta://`).
- `bun run sync:linux-gnome` → `scripts/sync-web.mjs` builds web and copies `dist` → `resources/web`.
- Capacitor uses its own copy with `base: "./"`; do not assume the two Vite configs stay identical forever.

### Meson

- `profile=default` → `cargo build --release`.
- Installs binary, desktop, metainfo, icons, and `resources/web` under `$prefix/share/pelta`.
- `PELTA_RESOURCE_ROOT` is set in the Meson devenv / Flatpak build env.

### Flatpak finish-args (security posture)

```yaml
finish-args:
  - --socket=wayland
  - --share=ipc
  - --device=dri
```

- **No** `--share=network` in the **running** app (offline reader). Network is only for **build** (`build-args: --share=network` while Cargo fetches crates).
- **No** X11 sockets.
- File open uses the portal / HTML file input / drag-drop into the WebView; prefer portals over broad `--filesystem=home`.
- Future Flathub: replace networked Cargo with offline `cargo-sources.json` / vendor.

### Sandbox / WebView hardening

- Custom scheme path traversal blocked (`..` rejected; canonicalize under web root).
- Scheme registered as **secure** + **CORS-enabled** so ES modules, workers, and WASM behave like https.
- Console messages mirrored to stdout in debug (`set_enable_write_console_messages_to_stdout`) — useful on Fedora smoke tests via `flatpak run`.

---

## Build & release

### On macOS (edit only)

WebKitGTK cannot run here. Sync assets and push; CI builds the Flatpak.

```bash
bun run sync:linux-gnome
bun run --filter @pelta/linux-gnome icons   # if icons missing
```

### On Linux (local)

```bash
sudo apt-get install libgtk-4-dev libwebkitgtk-6.0-dev libadwaita-1-dev meson  # or distro equivalents (libadwaita ≥ 1.9)
bun run sync:linux-gnome
cd apps/linux-gnome && cargo run
# or Meson:
meson setup _build -Dprofile=development && meson compile -C _build
```

### Flatpak (CI or local)

```bash
bun run sync:linux-gnome
bun run --filter @pelta/linux-gnome icons
# from apps/linux-gnome/packaging:
flatpak-builder --user --force-clean --install build-dir com.pelta.ComicReader.yml
flatpak run com.pelta.ComicReader
```

### GitHub Actions

Workflow: **Release Linux Flatpak** (`workflow_dispatch` or tag `v*`).

- Image: `gnome-50`
- Uploads raw `.flatpak` (`actions/upload-artifact@v7` with `archive: false`) — not a zip envelope
- Tags: attaches to the GitHub Release
- Dispatch: updates prerelease `linux-flatpak-latest`

Install:

```bash
flatpak install --user pelta-comic-reader-x86_64.flatpak
flatpak run com.pelta.ComicReader
```

---

## Keeping dependencies updated

| Piece | How |
|-------|-----|
| GNOME runtime | Bump `runtime-version` in the YAML **and** CI image tag together (`gnome-49` → `gnome-50` …). Watch Flathub EOL notices. |
| `gtk4` / `webkit6` | Keep major lines aligned (both 0.11 / 0.6 family today). Always enable a GTK feature set ≥ what webkit6’s gir expects. |
| `libadwaita` | Crate 0.9 pairs with gtk4 0.11 / glib 0.22. Bump its `v1_x` feature only when the GNOME runtime ships that libadwaita. |
| `cairo-rs` / glib stack | Transitive; if MSRV rises, bump SDK / rust-stable extension (do not pin ancient GNOME). |
| `apps/web` | Normal Vite dependency updates; re-sync into linux-gnome before Flatpak CI. |
| Flatpak action / Bun | Pin intentionally in the workflow; bump deliberately. |

After crate bumps, prefer verifying APIs against crates.io sources (`Bytes::from_owned`, builder methods) **before** pushing — Mac cannot `cargo check` WebKitGTK without a Linux SDK/container.

---

## Agent checklist (near-future work)

- [ ] Optional: JS↔Rust message handlers on `UserContentManager` if WASM limits force a native comic bridge
- [ ] Flathub submission: offline Cargo sources, appstream screenshots, stable branch
- [ ] aarch64 Flatpak matrix if demand appears
- [ ] Keep Wayland-only unless a clear accessibility need forces X11 (document any exception)

---

## Phase checklist

- [x] Planning + principles (Wayland-only, no file cap, author, icon)
- [x] Phase 1: GTK4 + WebKit6 skeleton
- [x] Phase 2: Embed `apps/web` + no-file-cap injection
- [x] Phase 3: Flatpak packaging (desktop, metainfo, icons)
- [x] Phase 4: CI Flatpak artifact
- [x] Meson + Cargo (gtk-rust-template pattern)
- [x] `pelta://` asset loading (CSS/JS)
- [x] Phase 5: **Stop Tauri Linux AppImage** — Flatpak is the only Linux desktop ship path

Historical detail: see [`PLAN.md`](./PLAN.md).
