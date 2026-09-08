# Pelta Comic Reader

No library, no login. Open a CBR, CBZ, or PDF and read. Nothing is saved except how far you got, and only until you close the file.

![Pelta Comic Reader demo](docs/demo.gif)

This is a beta. It works for daily reading, but things may still change.

Runs on Linux, macOS, and Windows from the same codebase. Built with [Tauri 2](https://tauri.app/) (Rust + Vite). The app stays small because it uses the web view already on your OS instead of shipping a browser. Archives are extracted natively in Rust.

The idea started on a Sunday morning. Someone gave me an old Microsoft Surface 5. I installed Cachy Linux on it, could not find a proper comic book reader then decided to build one. This is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by Afif Zafri, originally a JS webapp built to run inside a browser tab.

## Features
- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.cbt` , `.pdf`
- Smart upscaling so low-res scans look sharper on modern screens
- Auto contrast / tint correction for yellowed paper and faded ink
- Page matte that matches each page’s border color
- Lazy page loading
- Pinch-zoom, swipe / hotspot page turns, fullscreen
- Natural sort for archive page order
- No library, no collections — each file opens and reads on its own
- Fully offline

## Develop

Requirements: [Bun](https://bun.sh/), [Rust](https://rustup.rs/) stable, and Tauri [prerequisites](https://tauri.app/start/prerequisites/).

```bash
bun install
bun run tauri:dev
```

## Build locally

```bash
bun run tauri:build
```

Artifacts under `src-tauri/target/release/bundle/` (platform-specific: `.dmg` / `.app`, `.exe`, `.AppImage`). Linux ships as AppImage only. Windows ships as an NSIS installer (`.exe`). Regenerate the app icon from the vendored book glyph:

```bash
bun run icons:app
```

## Linux

The Linux release is a single `.AppImage`. Make it executable and run it:

```bash
chmod a+x Pelta*.AppImage
./Pelta*.AppImage
```

If an older AppImage dies with `Could not create default EGL display: EGL_BAD_PARAMETER`, grab a build from after this packaging fix. Those images no longer bundle `libwayland`; the host Mesa stack is used instead.

NVIDIA users who still see a blank window can try `WEBKIT_DISABLE_DMABUF_RENDERER=1` — see [Tauri Linux graphics notes](https://tauri.app/develop/debug/linux-graphics).

Linux uses GTK 3 + WebKitGTK 4.1, which is what Tauri 2 supports today. GTK 4 / WebKitGTK 6 is still unreleased upstream.

## WIP
- Icon
- Android
- iOS

## Contributors welcome
Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## License
MIT
