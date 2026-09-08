# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases under **0.x** are **beta**.

## [Unreleased]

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

[Unreleased]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/leonardobetti/PeltaComicReader/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/leonardobetti/PeltaComicReader/releases/tag/v0.1.0
