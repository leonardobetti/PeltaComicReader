# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases under **0.x** are **beta**.

## [Unreleased]

## [0.1.1] - 2026-09-08

### Changed

- Linux packaging is AppImage-only; `.deb` and `.rpm` are no longer built
- Windows packaging is NSIS (`.exe`) only; `.msi` is no longer built
- Show the raw page immediately, then swap in the enhanced image when it is ready
- Rasterize PDF pages once at the reader size instead of rendering and then enhancing
- Cap the in-memory page cache at 400 pages
- Drop the `@tabler/icons` package; UI glyphs stay as vendored SVGs
- Turn pages by decoding the next image off-screen, then swapping — the current page stays visible
- After open, lazily fetch nearby pages first and enhance (upscale / contrast / tint) in the background
- Fit each page to the stage height (width follows aspect) so the whole page is on screen without scrolling

### Fixed

- Linux AppImage abort `Could not create default EGL display: EGL_BAD_PARAMETER` caused by bundling the build host's `libwayland` instead of using the system copy
- Keep zip/tar archives open for the session; cache extracted RAR pages so turns do not reopen the file

## [0.1.0] - 2026-09-06

### Added

- Initial Pelta Comic Reader desktop app (Tauri 2 + Vite)
- Native CBR / CBZ / CBT extraction in Rust (`unrar-ng`, `zip`, `tar`)
- PDF reading via PDF.js in the same ephemeral reader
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

[Unreleased]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/leonardobetti/PeltaComicReader/releases/tag/v0.1.0
