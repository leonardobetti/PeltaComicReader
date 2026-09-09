# Pelta Comic Reader — Desktop App

Native desktop application built with Tauri 2 (Rust + Vite). Uses the web view already built into your OS, so the app stays small. Archives are extracted natively in Rust.

## Features

- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.cbt`, `.pdf`
- Smart upscaling for low-res scans
- Lanczos3 downscaling for oversized pages (macOS / Windows)
- Auto contrast / tint correction for yellowed pages
- Page matte that matches border color
- Lazy page loading
- Pinch-zoom, swipe navigation, fullscreen
- Natural sort for page order
- Fully offline, no sync

## Development

From the root:

```bash
bun install
bun run dev:tauri
```

Or from this directory:

```bash
bun install
bun run tauri:dev
```

Build locally:

```bash
bun run build:tauri
```

Or from this directory:

```bash
bun run tauri:build
```

Artifacts under `src-tauri/target/release/bundle/` (platform-specific: `.dmg` / `.app`, `.msi` / `.exe`, `.AppImage`).

## Generate App Icon

Regenerate the app icon from the Tabler book glyph:

```bash
bun run icons:app
```

## Linux Packaging

Linux ships as AppImage only. The build script runs `prepare:linux-bundler` automatically to ensure AppImage does not bundle `libwayland` (host Mesa stack is used instead).

To verify manually:
```bash
bash scripts/verify-linux-appimage.sh
```

## Tauri Configuration

See `src-tauri/tauri.conf.json` for app configuration. The Vite frontend is built into `../dist/` before Tauri packages it.

## Stack

- **Frontend**: Vite + vanilla JavaScript
- **Backend**: Rust (Tauri 2)
- **Archive extraction**: Rust (native, no wasm)
- **PDF rendering**: pdfjs-dist
- **Icons**: Tabler Icons
