# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases under **0.x** are **beta**.

## [Unreleased]

## [0.1.7] - 2026-10-03

### Changed

- Landing page download buttons serve the v0.1.7 macOS and Windows installers
- The Linux app (`apps/linux-gnome`) moved to its own public repository, [leonardobetti/pelta-cbr-linux](https://github.com/leonardobetti/pelta-cbr-linux), licensed under the GNU AGPL v3 or later. Its CI builds x86_64 and aarch64 Flatpak bundles for each release
- Landing site (`apps/site`) rebuilt with Next.js, React and Tailwind CSS, replacing the Astro site. Install dialog offers Apple silicon/Intel and x86_64/ARM64 builds
- macOS and Windows installers are hosted on the site (`/download/<version>/`); Linux bundles come from the latest pelta-cbr-linux release. Old `/download/peltacbr_0.2.*` links redirect to the current builds

### Added

- `install.sh` one-line installer for Linux (Flatpak) and macOS: `curl -fsSL https://peltacbr.vercel.app/install.sh | bash`
- `SHA256SUMS.txt` next to the desktop installers, linked from the install dialog

### Fixed

- Page turns no longer paint a blue translucent layer over the page. Tap zones, swipe, buttons, and the page slider stay as they were
- macOS v0.1.6 DMGs on the site are re-sealed with an ad-hoc signature. macOS reported the unsigned originals as damaged; it now asks for approval once in System Settings › Privacy & Security

### Removed

- Local Flatpak build and checks in `scripts/ci-local.sh` (now in pelta-cbr-linux)

## [0.1.6] - 2026-09-13

### Added

- Linux GNOME Flatpak shell (`apps/linux-gnome`): GTK 4 + WebKitGTK 6, Meson + Cargo, Wayland-only
- Custom `pelta://` URI scheme so the shared Vite web UI loads CSS/JS inside Flatpak
- CI workflow **Release Linux Flatpak** (raw `.flatpak` artifact + rolling `linux-flatpak-latest`)

### Changed

- Landing Download Linux link points at `pelta-comic-reader-x86_64.flatpak`
- Desktop release CI builds Tauri for **macOS and Windows only**

### Removed

- Tauri Linux AppImage packaging, CI jobs, and bundler/verify scripts

### Added

- New Pelta beta app icon (speech-bubble mark) for desktop builds
- Ko-fi support link in the README and landing page Download section
- README motivation story and restored demo GIF

### Changed

- README cleanup: simpler structure headings, single root docs surface
- App icon pipeline uses tracked Figma SVG (`apps/tauri/docs/app-icon.svg`) via `tauri icon`

### Removed

- Nested per-app READMEs under `apps/tauri`, `apps/web`, and `apps/site`

## [0.1.3] - 2026-09-09

### Added

- Bun workspaces monorepo: desktop (`apps/tauri`), browser reader (`apps/web`), landing site (`apps/site`)
- Browser reader with CBR/RAR, CBZ/ZIP, and PDF support (100 MB file size limit)
- Browser reader UI aligned with the desktop home and glass reader chrome
- Smart upscaling, contrast correction, page matte, pinch-zoom, swipe / hotspots, and fullscreen in the browser reader
- Lanczos3 downscaling for oversized pages on desktop (macOS / Windows; skipped on Linux)
- Biome formatter with Tailwind-style class sorting (no Prettier)
- Landing page scaffold (Astro + Tailwind; design still WIP)

### Changed

- Move the desktop app under `apps/tauri/` and update CI / release paths
- Fold build instructions into the Develop section of the README

### Fixed

- Linux WebKitGTK reliability: skip canvas enhancement on Linux, fixed white matte, AppImage `WEBKIT_DISABLE_DMABUF_RENDERER`
- Browser CBR opens via corrected libarchive.js worker / WASM paths

## [0.1.2] - 2026-09-08

### Changed

- Hide the top bar and progress dock while turning pages with keys, edge taps, or swipe; Esc or a tap on the top or bottom strip brings them back
- Soften the side chevron press so the buttons stay in place
- Drop “Ephemeral” from the home tagline

### Fixed

- Drop the 0.1.1 off-screen decode path that made page turns feel slow
- Warm the next five pages on each turn so large CBR/CBZ files do not flash a loading screen

## [0.1.1] - 2026-09-08

### Changed

- Linux packaging is AppImage-only; `.deb` and `.rpm` are no longer built

### Fixed

- Linux AppImage abort `Could not create default EGL display: EGL_BAD_PARAMETER` caused by bundling the build host's `libwayland` instead of using the system copy

## [0.1.0] - 2026-09-06

### Added

- Initial Pelta Comic Reader desktop app (Tauri 2 + Vite)
- Native CBR / CBZ / CBT extraction in Rust (`unrar-ng`, `zip`, `tar`)
- PDF reading via PDF.js in the same reader
- Smart upscaling for low-resolution pages
- Auto contrast / tint correction for yellowed or faded pages
- Page matte sampled from each page’s border color
- Lazy page loading and session-only reading progress
- Tablet-oriented navigation: hotspots, swipe, dock scrubber, fullscreen
- Pinch-zoom / pan on pages
- Natural sort for archive page order
- Tabler Icons for UI chrome and the app icon
- GitHub Actions release workflow for macOS, Linux (deb / rpm / AppImage), and Windows (msi / nsis)

### Fixed

- Windows MSI packaging rejects non-numeric SemVer prerelease labels (e.g. `beta.1`); app version is `0.1.0` while the GitHub Release stays marked as prerelease/beta

[Unreleased]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.4...HEAD
[0.1.4]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/leonardobetti/PeltaComicReader/releases/tag/v0.1.0
