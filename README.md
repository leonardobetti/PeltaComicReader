# Pelta Comic Reader

Pelta is a fast, private graphic novel and comic reader built to get out of the way and let you read. Its focus is speed, crisp page rendering, and a quiet interface with no accounts, no cloud sync, and no telemetry — fully offline and zombie-apocalypse proof.

It reads **CBZ**, **CBR** (RAR3 & RAR5), **CBT**, and **PDF** comics natively across **Linux**, **macOS**, **Windows**, and **Android**, backed by a single shared Rust core (`pelta-core`), plus a standalone zero-install browser reader.

### Why it exists

Someone handed me an old Surface they were not using. I put Fedora on it, then looked for something that would open `.cbr` / `.cbz` files well. There was not much that fitted, so I started building my own.

---

## Features

- **Formats:** `.cbz` / `.zip`, `.cbr` / `.rar` (RAR3 and RAR5 via vendored UnRAR), `.cbt` / `.tar`, and native `.pdf` (via `hayro`), detected by magic bytes so misnamed archives still open.
- **Local Comic Library:** Point Pelta at a folder on disk to browse nested folder stacks and loose issues, indexed in SQLite with `ComicInfo.xml` metadata, cover thumbnail caching, search, filters, Continue Reading, and safe file operations (copy-in, create folder, move, rename, system Trash). You can also open any standalone comic directly via CLI or drag-and-drop.
- **Crisp image pipeline:** HiDPI physical-pixel rendering, Lanczos3 and Mitchell scaling (`fast_image_resize`), automatic contrast / levels and CLAHE enhancement for aged paper and faded ink, and automatic page-border matte colour matching.
- **Reading experience:** Single-page and two-page spread modes (with automatic wide-splash detection), left-to-right and right-to-left (manga) reading directions, speculative page prefetching, hot-zone auto-hiding HUD, customisable keyboard shortcuts (native `⌘` on macOS, `Ctrl` on Linux/Windows), trackpad/touchpad/touchscreen swipe gestures, zoom and pan, and fullscreen.
- **Themes & languages:** Light Paper, Dark OLED, and System appearance with custom accent colours, translated into 8 languages (English, Português, Español, Français, Italiano, Русский, 中文, 日本語).
- **Private & offline:** No accounts, no tracking, no background sync. Everything lives locally on your machine.

---

## Tech stack

- **Core engine (`crates/pelta-core`):** Rust — archive decoding (`zip`, `tar`, `unrar-ng`, `hayro`), image processing (`image`, `zune-jpeg`, `fast_image_resize`), `ComicInfo.xml` parsing (`quick-xml`), BLAKE3 fingerprinting, and SQLite library storage (`rusqlite`).
- **Desktop app (`crates/pelta-desktop`):** Rust + [GPUI](https://www.gpui.rs/) (`gpui` 0.3 + `gpui-kit`) — GPU-accelerated native desktop app for:
  - **Linux** (`x86_64` AppImage, Wayland + X11, including Wayland `wl_touch` gestures)
  - **macOS** (Apple Silicon `arm64` & Intel `x86_64` `.dmg`, native menu bar and `⌘` shortcuts)
  - **Windows** (`x86_64` `.msi` installer built with WiX v4)
- **Android app (`apps/mobile` + `crates/pelta-mobile-ffi`):** Expo / React Native calling `pelta-core` over JNI (`arm64-v8a` APK) with 120fps touch gestures, pinch-zoom, and webtoon mode.
- **Landing site (`apps/site`):** [Astro](https://astro.build/) + Tailwind CSS, deployed to GitHub Pages.
- **Browser reader (`apps/web`):** Standalone web reader for zero-install reading in the browser.

> **Previous v0.1 release:** The earlier v0.1 codebase (Tauri desktop + Next.js site hosted at [peltacbr.vercel.app](https://peltacbr.vercel.app)) is preserved on the `legacy/v0.1` branch. The standalone Linux GTK 4 + libadwaita Flatpak app also continues in its own repository, [leonardobetti/pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux).

---

## Structure

This is a Cargo + Bun monorepo:

```text
/
├── crates/
│   ├── pelta-core/        # Shared Rust engine: archives, PDF, image pipeline, SQLite library
│   ├── pelta-desktop/     # Native GPUI desktop app (Linux, macOS, Windows)
│   └── pelta-mobile-ffi/  # JNI bridge exposing pelta-core to Android
├── apps/
│   ├── mobile/            # Expo / React Native Android app
│   ├── site/              # Astro + Tailwind CSS landing page (GitHub Pages)
│   └── web/               # Browser comic reader
├── packaging/
│   ├── linux/             # AppRun, .desktop entry, icons
│   ├── macos/             # 1024px PNG source for .icns bundle generation
│   └── windows/           # WiX v4 pelta.wxs installer, pelta.ico, pelta.rc
├── patches/
│   └── gpui_platform_linux/ # Wayland wl_touch patch for GPUI on Linux
├── scripts/               # AppImage, Android APK, and local CI scripts
├── tests/fixtures/        # Archive and auto-matte test fixtures
├── Cargo.toml             # Root Rust workspace
└── package.json           # Root Bun workspace config
```

---

## Prerequisites

- [Rust](https://rustup.rs/) 1.92 or newer (plus a C++ toolchain for vendored UnRAR)
- [Bun](https://bun.sh/) (for the landing site, browser reader, and mobile app)
- **Linux desktop build deps (Ubuntu/Debian):** `build-essential g++ pkg-config libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libfontconfig1-dev libvulkan-dev libfreetype6-dev`
- **Windows installer:** [.NET SDK + WiX v4](https://wixtoolset.org/) (`dotnet tool install --global wix --version 4.0.5`)
- **Android APK:** Android SDK, NDK `27.3.13750724`, Java 17, and `cargo-ndk`

---

## Build & develop

### Desktop app (`pelta-desktop`)

Build and run natively on Linux, macOS, or Windows:

```bash
cargo build --release -p pelta-desktop
./target/release/pelta-desktop
./target/release/pelta-desktop path/to/comic.cbz
```

Pack a portable Linux `x86_64` AppImage (build on Ubuntu 22.04 / glibc 2.35 for broad distro compatibility):

```bash
bash scripts/build-appimage.sh
chmod +x dist/PeltaComicReader-*-x86_64.AppImage
./dist/PeltaComicReader-*-x86_64.AppImage
```

If FUSE is unavailable on the host:

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./dist/PeltaComicReader-*-x86_64.AppImage
```

### Android app (`apps/mobile`)

Build a local sideload APK (`arm64-v8a`):

```bash
bash scripts/build-android-apk.sh
adb install -r dist/PeltaComicReader-*-android.apk
```

Pass `--clean` to regenerate `apps/mobile/android` before Gradle.

### Landing site & browser reader

Install JS dependencies from the root:

```bash
bun install
```

Run dev servers:

```bash
bun run dev:site    # Astro landing site (apps/site)
bun run dev:web     # Browser reader (apps/web)
```

Build static bundles:

```bash
bun run build:site  # → apps/site/dist/
bun run build:web   # → apps/web/dist/
bun run build:all
```

### Tests, lint & formatting

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
bun run format      # Biome (Prettier is not used)
bun run check
```

Mirror local checks in one script:

```bash
bash scripts/ci-local.sh --rust-check --lint
```

---

## CI & releases

- **`.github/workflows/desktop-ci.yml`:** Runs `cargo test --workspace` and `cargo build --release -p pelta-desktop` across Linux (`ubuntu-22.04` + Clippy), macOS (`macos-15` arm64 & `macos-15-intel` x86_64), and Windows (`windows-latest` + WiX MSI smoke test).
- **`.github/workflows/release.yml`:** On `v*` tags (or manual dispatch), builds and publishes the Linux AppImage, macOS arm64 & x86_64 DMGs, Windows MSI, Android APK, and `SHA256SUMS.txt` to GitHub Releases.
- **`.github/workflows/pages.yml`:** Builds `apps/site` and deploys it to GitHub Pages on pushes to `main`.

---

## Notes

- Pelta originally started as a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by [Afif Zafri](https://github.com/afzafri).
- The frozen Capacitor Android v1 app is archived at [leonardobetti/pelta-cbr-android](https://github.com/leonardobetti/pelta-cbr-android).

## Contributors

Issues, ideas, and pull requests are welcome — especially around copy, packaging, and platform polish.

## Support

If you find Pelta useful, you can [buy me a coffee on Ko-fi](https://ko-fi.com/leonardobetti).

## License

[MIT](LICENSE). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party licensing details.
