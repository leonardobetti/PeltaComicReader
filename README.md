# Pelta Comic Reader

Fast, minimalist comic reader. No library, no login, no loading screen. Reads CBR, CBZ, and PDF comics. Drag a file in, and you're reading. Nothing is saved except how far you got, and only until you close the file.

![Pelta Comic Reader demo](apps/tauri/docs/demo.gif)

Available as a native desktop app (macOS, Windows, Linux) or directly in your browser — no installation required.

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

### apps/web — Browser Reader

Web-based comic reader. Drag and drop a comic file to read instantly, no installation required. Runs entirely in your browser.

### apps/site — Landing Page

Marketing site built with Astro, Tailwind CSS, and Motion. Clean Apple-style design.

## Features

- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.cbt`, `.pdf` (all working in desktop and browser)
- Smart upscaling so low-res scans look sharper on modern screens (desktop)
- Lanczos3 downscaling for oversized pages (desktop; macOS / Windows)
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

## Develop

Install dependencies from the root:

```bash
bun install
```

This installs dependencies for all three apps using Bun workspaces.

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

Build locally:

```bash
bun run build:all
```

Or build individual apps:

```bash
bun run build:tauri   # Desktop app → apps/tauri/src-tauri/target/release/bundle/
bun run build:web     # Browser reader → apps/web/dist/
bun run build:site    # Landing site → apps/site/dist/
```

Format with [Biome](https://biomejs.dev/) (no Prettier):

```bash
bun run format
bun run check
```

## Development Notes

- This is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri), originally a JS webapp built to run inside a browser tab.
- The desktop app was adapted to Tauri 2, and the monorepo now includes a standalone browser reader and marketing site.
- `packages/` is reserved for future shared code (e.g. reader UI components shared between desktop and web).

## Why Pelta?

I was given an old Microsoft Surface by someone, installed Linux on it, and realised there weren't good CBR/CBZ comic readers for Linux — so I decided to build one.

## WIP

- Icon refinement
- ~~WebApp~~
- Landing Page
- Android app
- iOS app

## Contributors Welcome

Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## Support

If you find Pelta useful, you can [buy me a coffee on Ko-fi](https://ko-fi.com/leonardobetti).

## License

MIT
