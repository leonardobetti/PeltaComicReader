# Pelta Comic Reader

> **v0.2 branch:** `feat/v0.2-gpui-library` is the transition to a unified Rust workspace, a native GPUI desktop app, and a Comic Library. `apps/tauri` is retired on this branch. The browser reader and landing site are unchanged.

## Desktop app (v0.2)

The native Linux app is `pelta-desktop`, a Wayland-only GPUI reader. Build and run it from the repo root:

```bash
cargo build --release -p pelta-desktop
./target/release/pelta-desktop
./target/release/pelta-desktop path/to/comic.cbz
```

Pack a Linux `x86_64` AppImage:

```bash
bash scripts/build-appimage.sh
chmod +x dist/PeltaComicReader-0.2.0-x86_64.AppImage
./dist/PeltaComicReader-0.2.0-x86_64.AppImage
```

The AppImage bundles only `pelta-desktop`, the desktop file, `AppRun`, and icons. It uses the host copies of glibc, Wayland, the Vulkan loader, Mesa/GPU drivers, and fontconfig. The machine that runs it needs:

- a Wayland compositor
- a Vulkan loader and GPU ICD
- `fontconfig`
- `libxkbcommon`
- `xdg-desktop-portal` for native file pickers

If FUSE is unavailable:

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./dist/PeltaComicReader-0.2.0-x86_64.AppImage
```

Build the AppImage on Ubuntu 22.04 or another glibc 2.35 host when you need a portable binary. A newer build host raises the minimum glibc of the resulting AppImage.

## Android app (v0.2)

The Android app lives in `apps/mobile` (Expo / React Native + `pelta-core`). Build a local sideload APK from the repo root. This needs `ANDROID_HOME`, NDK `27.3.13750724`, Java 17, and `cargo-ndk`:

```bash
bash scripts/build-android-apk.sh
adb install -r dist/PeltaComicReader-0.2.0-android.apk
```

Pass `--clean` to regenerate `apps/mobile/android` before Gradle. The release APK is signed with the Android debug keystore so `adb install` works for local testing.

Pelta is a comic reader for people who want to open a file and read. Its emphasis is on speed, a small surface area also staying out of the way. There is no library, no sync, and no account. Pelta does not keep a catalogue of your comics — on the contrary, each file opens on its own, and the only thing retained is how far you got, and only until you close the file.

It reads CBR, CBZ, CBT, and PDF comics on a native desktop app (macOS, Windows), as a Linux Flatpak (GNOME / Wayland), or in the browser with no installation.

Desktop uses Tauri on macOS and Windows. The Linux app is a native GTK 4 + libadwaita Flatpak developed in its own public repository, [leonardobetti/pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux).

The former Capacitor Android app was extracted to [leonardobetti/pelta-cbr-android](https://github.com/leonardobetti/pelta-cbr-android), where it is frozen. Android will return in Pelta v2.0.

This is a beta release. The reading experience is usable day to day, but features and behaviour may still change before a stable version.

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

This is a Bun + Cargo monorepo. On this branch the desktop Tauri app is retired; the Rust workspace currently holds `crates/pelta-core`.

```
/
├── apps/
│   ├── web/           # Browser reader
│   └── site/          # Landing page
├── crates/
│   └── pelta-core/    # Archive reading, page decoding, image processing
├── packages/          # Shared code (reserved)
├── Cargo.toml         # Root Rust workspace
└── package.json       # Root Bun workspace config
```

**apps/web (browser reader)**  
Web-based reader. Drag and drop a comic to read in the browser with no installation.

**apps/site (landing page)**  
Marketing site built with Next.js, React, Tailwind CSS and Tabler icons, deployed on Vercel at [peltacbr.vercel.app](https://peltacbr.vercel.app). It also serves the one-line installer (`public/install.sh`) and the download links:

- macOS and Windows installers are hosted by the site under `public/download/<version>/`. To ship a new version, add the files there and bump `DESKTOP_VERSION` in `apps/site/lib/downloads.ts`.
- Linux Flatpak bundles come from the latest [pelta-cbr-linux release](https://github.com/leonardobetti/pelta-cbr-linux/releases); the site picks up new releases within an hour.
- Stable links such as `/download/pelta-macos-arm64.dmg` or `/download/pelta-linux-x86_64.flatpak` always point at the current build.

## Prerequisites

- [Bun](https://bun.sh/) (required for the web reader and landing site)
- [Rust](https://rustup.rs/) 1.92 or newer (`pelta-core`; a C++ toolchain is required to build vendored UnRAR)

## Develop

Install dependencies from the root:

```bash
bun install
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

Build everything:

```bash
bun run build:all
```

Or build one app:

```bash
bun run build:web     # → apps/web/dist/
bun run build:site    # → apps/site/.next/
cargo test -p pelta-core
```

Format with [Biome](https://biomejs.dev/) (Prettier is not used):

```bash
bun run format
bun run check
```

## Local CI

Desktop packaging is **local only** on this branch — GitHub Actions still builds the landing site and lints `install.sh` (`.github/workflows/ci.yml`). Tag pushes no longer run the retired Tauri release job.

On Linux, mirror the full CI locally:

```bash
bash scripts/ci-local.sh                # install + web + site + install.sh lint
bash scripts/ci-local.sh --rust-check   # also cargo test + clippy for the workspace
```

It runs `bun install --frozen-lockfile`, the web and site builds and `shellcheck` on the installer. It then prints a PASS/FAIL/SKIP summary and exits non-zero on failure. Optional flags: `--lint` (Biome) and `--rust-check`. Keep the script useful when packaging changes.

## Notes

- Pelta is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri), originally a JavaScript web app for the browser.
- This branch retires the Tauri desktop app and imports `pelta-core` from [pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux) under MIT. The monorepo still includes a standalone browser reader and a landing site.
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

[MIT](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the `pelta-core` relicense note and reserved third-party sections.
