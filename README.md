# Pelta Comic Reader

Pelta is a comic reader for people who want to open a file and read. Its emphasis is on speed, a small surface area also staying out of the way. There is no library, no sync, and no account. Pelta does not keep a catalogue of your comics — on the contrary, each file opens on its own, and the only thing retained is how far you got, and only until you close the file.

It reads CBR, CBZ, CBT, and PDF comics on a native desktop app (macOS, Windows), as a Linux Flatpak (GNOME / Wayland), or in the browser with no installation.

Desktop uses Tauri on macOS and Windows. The Linux app is a native GTK 4 + libadwaita Flatpak developed in its own public repository, [leonardobetti/pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux).

The former Capacitor Android app was extracted to [leonardobetti/pelta-cbr-android](https://github.com/leonardobetti/pelta-cbr-android), where it is frozen. Android will return in Pelta v2.0.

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

This is a Bun workspaces monorepo with three apps:

```
/
├── apps/
│   ├── tauri/         # Desktop app — macOS / Windows (Tauri)
│   ├── web/           # Browser reader
│   └── site/          # Landing page
├── packages/          # Shared code (reserved)
└── package.json       # Root workspace config
```

**apps/tauri (macOS / Windows)**  
Native desktop app built with Tauri (Rust + Vite). Linux AppImage shipping was removed in favour of Flatpak.

**apps/web (browser reader)**  
Web-based reader. Drag and drop a comic to read in the browser with no installation.

**apps/site (landing page)**  
Marketing site built with Next.js, React, Tailwind CSS and Tabler icons, deployed on Vercel at [peltacbr.vercel.app](https://peltacbr.vercel.app). It also serves the one-line installer (`public/install.sh`) and the download links:

- macOS and Windows installers are hosted by the site under `public/download/<version>/`. To ship a new version, push a `v*` tag: `.github/workflows/desktop.yml` builds, verifies the macOS DMGs with `scripts/verify-macos-dmg.sh`, and publishes a GitHub release with `SHA256SUMS.txt`. Copy its three installers into `public/download/<version>/` and bump `DESKTOP_VERSION` in `apps/site/lib/downloads.ts`.
- Linux Flatpak bundles come from the latest [pelta-cbr-linux release](https://github.com/leonardobetti/pelta-cbr-linux/releases); the site picks up new releases within an hour.
- Stable links such as `/download/pelta-macos-arm64.dmg` or `/download/pelta-linux-x86_64.flatpak` always point at the current build.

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

Opens at [http://localhost:3000](http://localhost:3000), or the next free port if the browser reader is already running.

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
bun run build:site    # → apps/site/.next/
```

Format with [Biome](https://biomejs.dev/) (Prettier is not used):

```bash
bun run format
bun run check
```

## Local CI

Desktop (Tauri) and Capacitor builds are **local only** — they are not run on GitHub Actions. The only Actions workflow builds the landing site and lints `install.sh` (`.github/workflows/ci.yml`). The Linux Flatpak is built and released by the [pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux) repository.

On Linux, mirror the full CI locally:

```bash
bash scripts/ci-local.sh                # install + web + site + install.sh lint
bash scripts/ci-local.sh --tauri-check  # optional: cargo check apps/tauri
```

It runs `bun install --frozen-lockfile`, the web and site builds and `shellcheck` on the installer. It then prints a PASS/FAIL/SKIP summary and exits non-zero on failure. Optional flags: `--lint` (Biome) and `--tauri-check`. Keep the script useful when packaging changes.

## Notes

- Pelta is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri), originally a JavaScript web app for the browser.
- The desktop app uses Tauri 2 on macOS/Windows. Linux ships as a GNOME Flatpak from [pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux). The monorepo also includes a standalone browser reader and a landing site.
- `packages/` is reserved for shared code (for example reader UI used by both desktop and web).

## Work in progress

- Icon refinement
- Landing page
- Android app (Pelta v2.0; see [pelta-cbr-android](https://github.com/leonardobetti/pelta-cbr-android) for the frozen Capacitor version)
- iOS app

## Contributors

Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## Support

If you find Pelta useful, you can [buy me a coffee on Ko-fi](https://ko-fi.com/leonardobetti).

## License

[MIT](LICENSE). The Linux app in [pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux) is licensed separately under the GNU AGPL v3 or later.
