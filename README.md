# Pelta Comic Reader

No library, no login and no loading screen. It reads graphic novels saved as CBR, CBZ, and PDF. Pelta Comic Reader is blazing fast and minimalist. Drag a file in, and you're reading. Nothing is saved except how far you got, and only until you close the file.

![Pelta Comic Reader demo](docs/demo.gif)

This is a beta release: the reading experience is usable day to day, but features and behavior may still change before a stable version.

Runs on Linux, macOS, and Windows from the same codebase. Built with [Tauri 2](https://tauri.app/) (Rust + Vite), which is why the app itself stays small — it uses the web view already built into your OS instead of shipping a browser inside it. Archives are extracted natively in Rust.

This is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri), originally a JS webapp built to run inside a browser tab. 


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
- Fully offline, nothing to sync (zombie-apocalypse proof)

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

Artifacts under `src-tauri/target/release/bundle/` (platform-specific: `.dmg` / `.app`, `.msi` / `.exe`, `.AppImage`). Linux ships as AppImage only. Regenerate the app icon from the Tabler book glyph:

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

**Linux-specific reader behavior:** For WebKitGTK reliability, the Linux build uses a simplified rendering path that skips canvas enhancement (upscaling, auto-levels, unsharp mask) and uses a fixed white background instead of sampling page matte. macOS and Windows retain the full smart enhancement pipeline. The AppImage automatically sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` for improved stability.

Linux uses GTK 3 + WebKitGTK 4.1, which is what Tauri 2 supports today. GTK 4 / WebKitGTK 6 is still unreleased upstream.

## WIP
- Icon
- Android
- iOS

## Contributors welcome
Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## License
MIT
