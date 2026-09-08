# Pelta Comic Reader

Fast, minimalist comic reader. No library, no login, no loading screen. Reads CBR, CBZ, and PDF comics. Drag a file in, and you're reading. Nothing is saved except how far you got, and only until you close the file.

Available as a **native desktop app** (macOS, Windows, Linux) or directly **in your browser** — no installation required.

This is a beta release: the reading experience is usable day to day, but features and behavior may still change before a stable version.

## Monorepo Structure

This is a Bun workspaces monorepo containing three apps:

```
/
├── apps/
│   ├── tauri/         # Desktop app (Rust + Tauri + Vite)
│   ├── web/           # Browser reader (Vite + TypeScript)
│   └── site/          # Marketing landing page (Astro + Tailwind)
├── packages/          # Shared code (future: reader UI components)
└── package.json       # Root workspace config
```

### apps/tauri — Desktop App

The native desktop application built with Tauri 2 (Rust + Vite). Uses the web view already built into your OS, so the app stays small. Archives are extracted natively in Rust.

[Read more →](apps/tauri/README.md)

### apps/web — Browser Reader

Web-based comic reader. Drag and drop a comic file to read instantly, no installation required. Runs entirely in your browser.

[Read more →](apps/web/README.md)

### apps/site — Landing Page

Marketing site built with Astro, Tailwind CSS, and Motion. Clean Apple-style design.

[Read more →](apps/site/README.md)

## Features

- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.cbt`, `.pdf` (all working in desktop and browser)
- Smart upscaling so low-res scans look sharper on modern screens (desktop)
- Auto contrast / tint correction for yellowed paper and faded ink (desktop)
- Page matte that matches each page's border color (desktop)
- Lazy page loading
- Pinch-zoom, swipe / hotspot page turns, fullscreen
- Natural sort for archive page order
- No library, no collections — each file opens and reads on its own
- Fully offline, nothing to sync (zombie-apocalypse proof)

## Prerequisites

- [Bun](https://bun.sh/) (required for all apps)
- [Rust](https://rustup.rs/) stable + Tauri [prerequisites](https://tauri.app/start/prerequisites/) (required for desktop app only)

## Getting Started

### Install dependencies from root

```bash
bun install
```

This installs dependencies for all three apps using Bun workspaces.

### Run apps individually

**Desktop app:**
```bash
bun run dev:tauri
```

**Browser reader:**
```bash
bun run dev:web
```
Opens at [http://localhost:3000](http://localhost:3000)

**Landing site:**
```bash
bun run dev:site
```
Opens at [http://localhost:4321](http://localhost:4321)

Or `cd` into any app and run `bun run dev` directly:

```bash
cd apps/tauri
bun run tauri:dev
```

### Build

**Build everything:**
```bash
bun run build:all
```

**Build individual apps:**
```bash
bun run build:tauri   # Desktop app → apps/tauri/src-tauri/target/release/bundle/
bun run build:web     # Browser reader → apps/web/dist/
bun run build:site    # Landing site → apps/site/dist/
```

## Desktop App — Linux Notes

The Linux release is a single `.AppImage`. Make it executable and run it:

```bash
chmod a+x Pelta*.AppImage
./Pelta*.AppImage
```

If an older AppImage dies with `Could not create default EGL display: EGL_BAD_PARAMETER`, grab a build from after the packaging fix. Those images no longer bundle `libwayland`; the host Mesa stack is used instead.

**Linux-specific reader behavior:** For WebKitGTK reliability, the Linux build uses a simplified rendering path that skips canvas enhancement (upscaling, auto-levels, unsharp mask) and uses a fixed white background instead of sampling page matte. macOS and Windows retain the full smart enhancement pipeline. The AppImage automatically sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` for improved stability.

Linux uses GTK 3 + WebKitGTK 4.1, which is what Tauri 2 supports today. GTK 4 / WebKitGTK 6 is still unreleased upstream.

## Development Notes

- This is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri), originally a JS webapp built to run inside a browser tab.
- The desktop app was adapted to Tauri 2, and the monorepo now includes a standalone browser reader and marketing site.
- `packages/` is reserved for future shared code (e.g. reader UI components shared between desktop and web).

## WIP

- Icon refinement
- Android app
- iOS app

## Contributors Welcome

Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## License

MIT
