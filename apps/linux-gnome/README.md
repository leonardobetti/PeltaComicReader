# Pelta Comic Reader — Linux GNOME Edition

**Status:** Early development (Phase 1–2 kickoff)  
**Author:** Leonardo Betti

Linux distribution of Pelta using the official GNOME stack:

- **Toolkit:** GTK 4 + WebKitGTK 6.0
- **Runtime:** `org.gnome.Platform//50` (Flatpak)
- **Display:** **Wayland only** (no X11 fallback)
- **Frontend:** embeds `apps/web` (same Capacitor-style approach)

macOS/Windows stay on Tauri (`apps/tauri`). Android stays on Capacitor (`apps/capacitor`).

## Principles

| Principle | Detail |
|-----------|--------|
| Wayland-native | Flatpak `finish-args` use `--socket=wayland` only — never `fallback-x11` / `x11` |
| No file size cap | Desktop shell injects `window.__PELTA_NO_FILE_CAP__`; 1 GB+ CBR allowed. Browser/Capacitor keep the 800 MiB cap |
| Same web UI | Build `apps/web`, sync into `resources/web/` |
| Branding | Author **Leonardo Betti**; app icon from current brand (`apps/site/public/icon.svg`) |
| AppImage | Deprecated for Linux once Flatpak ships; Tauri Linux AppImage remains until then |

## Architecture (v1)

```
apps/linux-gnome/          GTK4 + WebKitGTK6 thin shell
  └── resources/web/       synced from apps/web/dist
apps/web/                  reader UI (File API + archives/PDF)
```

Native Tauri `comic.rs` bridge is **deferred** until/unless WebView WASM limits require it.

The Flatpak shell loads the same `apps/web` build over a custom **`pelta://localhost`** scheme (not raw `file://`), so Vite absolute paths like `/assets/…` resolve the same way they do in the browser / Capacitor.

## Documentation

Full phased plan: [`PLAN.md`](./PLAN.md) (update finish-args mentally: Wayland-only; no X11).

## Mac development note

You cannot run WebKitGTK6 on macOS. Edit here, build Flatpak via GitHub Actions (Linux), test on a Wayland Linux machine.

```bash
# On Mac — sync web assets for packaging (does not run the GTK app)
bun run --filter @pelta/linux-gnome sync:web
```

## Linux local build (Wayland session)

```bash
# Ubuntu 24.04+
sudo apt-get install libgtk-4-dev libwebkitgtk-6.0-dev

cd apps/linux-gnome
bun run sync:web   # or: node scripts/sync-web.mjs
cargo run
```

## Flatpak

Canonical build: **Meson + Cargo + Flatpak** (same pattern as [gtk-rust-template](https://gitlab.gnome.org/World/Rust/gtk-rust-template)).

| File | Role |
|------|------|
| `meson.build` | Orchestrates Cargo build + installs desktop/metainfo/icons/web |
| `data/` | Desktop entry, AppStream, hicolor icons |
| `packaging/com.pelta.ComicReader.yml` | Flatpak manifest (`org.gnome.Platform//50`, Wayland-only) |

CI: `.github/workflows/release-linux-flatpak.yml`

## Checklist

- [x] Planning + principles (Wayland-only, no file cap, author, icon)
- [x] Phase 1: GTK4 + WebKit6 skeleton (run on Linux / CI)
- [x] Phase 2: Embed `apps/web` + no-file-cap injection
- [x] Phase 3: Flatpak packaging (desktop, metainfo, icons)
- [x] Phase 4: CI Flatpak artifact (`release-linux-flatpak.yml`)
- [x] Meson + Cargo Flatpak flow (gtk-rust-template pattern)
- [ ] Phase 5: Stop Tauri AppImage for Linux (after smoke on Wayland PC)

```bash
bun run sync:linux-gnome
bun run --filter @pelta/linux-gnome icons
# On Linux with Flatpak tooling:
cd apps/linux-gnome/packaging
flatpak-builder --user --force-clean --install build-dir com.pelta.ComicReader.yml
flatpak run com.pelta.ComicReader
```

CI: Actions → **Release Linux Flatpak** → Run workflow. Download the `.flatpak` artifact onto your Wayland Linux PC.
