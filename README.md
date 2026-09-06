# Pelta Comic Reader

Desktop comic reader for **CBR / CBZ / CBT**. Ephemeral by design: open a comic, read it, close it — no library or collections. Progress lasts only for the current session.

Built with [Tauri 2](https://tauri.app/) (Rust + Vite web UI). Archives are extracted natively in Rust. UI icons from [Tabler Icons](https://tabler.io/icons).

**Versioning:** [Semantic Versioning 2.0.0](https://semver.org/) (`MAJOR.MINOR.PATCH`). App version is kept in sync across `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.

## Features

- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.cbt` / `.tar`
- Lazy page loading (`get_page` from Rust)
- Pinch-zoom, swipe / hotspot page turns, fullscreen
- Natural sort for archive page order
- Offline desktop app (Linux, macOS, Windows)

## Develop

Requirements: [Bun](https://bun.sh/), [Rust](https://rustup.rs/) stable, and Tauri [prerequisites](https://tauri.app/start/prerequisites/).

```bash
bun install
bun run tauri:dev
```

## Build locally

```bash
bun run tauri:build
```

Artifacts land under `src-tauri/target/release/bundle/` (platform-specific: `.dmg` / `.app`, `.msi` / `.exe`, `.deb` / `.rpm` / `.AppImage`, etc.).

Regenerate the app icon from the Tabler book glyph:

```bash
bun run icons:app
```

## Releases (CI)

GitHub Actions builds installers for:

| OS | Runner | Packages |
|----|--------|----------|
| macOS Apple Silicon | `macos-latest` | `.app` / `.dmg` (`aarch64`) |
| macOS Intel | `macos-latest` | `.app` / `.dmg` (`x86_64`) |
| Linux x64 | `ubuntu-22.04` | `.deb`, **`.rpm` (Fedora/RHEL)**, `.AppImage` |
| Windows x64 | `windows-latest` | `.msi` / NSIS |

**Publish a SemVer release:**

```bash
# bump version in package.json, tauri.conf.json, Cargo.toml, then:
git tag v0.1.0
git push origin v0.1.0
```

Or run the **Release** workflow manually (`workflow_dispatch`). Draft GitHub Releases are created with the built assets.

Code signing (Apple / Windows) is optional and needs extra secrets when you are ready for distribution outside your machine.

## Flatpak (later)

Not packaged yet. When you want Flathub / Flatpak:

1. Keep shipping a Linux build from CI (AppImage/deb/rpm is enough to start).
2. Add a Flatpak manifest that wraps the same Tauri binary (or rebuild with the Flatpak SDK).
3. Publish via Flathub’s review process.

The current Linux CI artifacts are a good base for that work — no blocker in the app architecture.

## Project layout

```
src/                 # Vite frontend
src-tauri/           # Tauri + Rust extraction
.github/workflows/   # CI + release
scripts/             # Icon generation helpers
```

## License

MIT — based on [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by Afif Zafri, with desktop/Tauri changes for Pelta.
