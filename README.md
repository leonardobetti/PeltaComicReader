# Pelta Comic Reader

Pelta is a comic reader for people who want to open a file and read. Its emphasis is on speed, a small surface area also staying out of the way. There is no library, no sync, and no account. Pelta does not keep a catalogue of your comics — on the contrary, each file opens on its own, and the only thing retained is how far you got, and only until you close the file.

It reads CBR, CBZ, CBT, and PDF comics on a native desktop app (macOS, Windows), as a Linux Flatpak (GNOME / Wayland), in the browser with no installation, or as an Android sideload APK.

Desktop uses Tauri on macOS and Windows. Linux uses a GTK 4 + WebKitGTK 6 Flatpak (`apps/linux-gnome`). Android uses Capacitor (system WebView) — same reader UI, local files via SAF.

This is a beta release. The reading experience is usable day to day, but features and behaviour may still change before a stable version.

![Pelta Comic Reader demo](apps/tauri/docs/demo.gif)

### Why it exists

Someone handed me an old Surface they were not using. I put Fedora on it, then looked for something that would open `.cbr` / `.cbz` files well. There was not much that fitted, so I started building my own.

## Features

- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.pdf`
- Smart upscaling so low-resolution scans read more clearly on modern screens
- Lanczos3 downscaling for oversized pages
- Automatic contrast and tint correction for yellowed paper and faded ink
- Page matte matched to each page's border colour
- Lazy page loading
- Pinch-zoom, swipe / hotspot page turns, fullscreen
- Natural sort for archive page order
- No library or collections — each file opens and reads on its own
- Fully offline, nothing to sync (zombie-apocalypse proof)

## Structure

This is a Bun workspaces monorepo with five apps:

```
/
├── apps/
│   ├── tauri/         # Desktop app — macOS / Windows (Tauri)
│   ├── linux-gnome/   # Linux Flatpak — GTK4 + WebKitGTK6
│   ├── capacitor/     # Android sideload APK (Capacitor)
│   ├── web/           # Browser reader
│   └── site/          # Landing page
├── packages/          # Shared code (reserved)
└── package.json       # Root workspace config
```

**apps/tauri (macOS / Windows)**  
Native desktop app built with Tauri (Rust + Vite). Linux AppImage shipping was removed in favour of Flatpak.

**apps/linux-gnome (Linux Flatpak)**  
Wayland-only GNOME shell. Embeds the same `apps/web` UI. See [`apps/linux-gnome/README.md`](apps/linux-gnome/README.md).

**apps/capacitor (Android)**  
Sideload APK built with Capacitor. Uses the system WebView (not Tauri on Android). Opens comics from device storage; CBR/RAR via WASM.

**apps/web (browser reader)**  
Web-based reader. Drag and drop a comic to read in the browser with no installation.

**apps/site (landing page)**  
Marketing site built with Astro, Tailwind CSS, and Motion.

## Prerequisites

- [Bun](https://bun.sh/) (required for all apps)
- [Rust](https://rustup.rs/) stable, plus Tauri [prerequisites](https://tauri.app/start/prerequisites/) (desktop app only)

## Develop

Install dependencies from the root:

```bash
bun install
```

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

Or change into any app and run `bun run dev` there:

```bash
cd apps/tauri
bun run tauri:dev
```

Build everything:

```bash
bun run build:all
```

Or build one app:

```bash
bun run build:tauri   # → apps/tauri/src-tauri/target/release/bundle/
bun run build:web     # → apps/web/dist/
bun run build:site    # → apps/site/dist/
```

Format with [Biome](https://biomejs.dev/) (Prettier is not used):

```bash
bun run format
bun run check
```

## Notes

- Pelta is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri), originally a JavaScript web app for the browser.
- The desktop app uses Tauri 2 on macOS/Windows. Linux ships as a GNOME Flatpak. The monorepo also includes a standalone browser reader and a landing site.
- `packages/` is reserved for shared code (for example reader UI used by both desktop and web).

## Work in progress

- Icon refinement
- Landing page
- Android app
- iOS app

## Contributors

Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## Support

If you find Pelta useful, you can [buy me a coffee on Ko-fi](https://ko-fi.com/leonardobetti).

## License

MIT
