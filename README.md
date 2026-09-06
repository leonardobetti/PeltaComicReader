# Pelta Comic Reader

**Blazing fast. Minimalist.** Open a comic. Read it. Close it. That's the whole app.

Pelta has no library screen, no accounts, and no settings to dig through before you get to a page. Drag a file in, and you're reading. Nothing is saved except how far you got, and only until you close the file.

Runs on Linux, macOS, and Windows from the same codebase. Built with [Tauri 2](https://tauri.app/) (Rust + Vite), which is why the app itself stays small — it uses the web view already built into your OS instead of shipping a browser inside it. Archives are extracted natively in Rust. UI icons from [Tabler Icons](https://tabler.io/icons).

This is a fork of [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by Afif Zafri, originally a JavaScript app built to run inside a browser tab. Pelta keeps the reading experience and rebuilds it as a real desktop app.

**Versioning:** [Semantic Versioning 2.0.0](https://semver.org/) (`MAJOR.MINOR.PATCH`). Current releases are **0.x beta** — features and behavior may still change before a stable `1.0.0`. App version is kept in sync across `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.

## Features

- Open comics via file dialog or drag-and-drop
- Formats: `.cbr` / `.rar`, `.cbz` / `.zip`, `.cbt` / `.tar`, **`.pdf`**
- Smart upscaling so low-res scans look sharper on modern screens
- Auto contrast / tint correction for yellowed paper and faded ink
- Page matte that matches each page’s border color
- Lazy page loading (`get_page` from Rust; PDF via PDF.js)
- Pinch-zoom, swipe / hotspot page turns, fullscreen
- Natural sort for archive page order
- No library, no collections — each file opens and reads on its own
- Fully offline, on Linux, macOS, and Windows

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

Draft GitHub Releases are created from version tags (`v*`) or a manual **Release** workflow run. Code signing (Apple / Windows) is optional and needs extra secrets for wider distribution.

## Contributors welcome

Issues, ideas, and pull requests are welcome — especially around reading UX, packaging, and platform polish. Keep changes focused; the product goal is a fast, ephemeral reader with almost no chrome.

## License

MIT — based on [Web Comic Reader](https://github.com/afzafri/Web-Comic-Reader) by Afif Zafri, with desktop/Tauri changes for Pelta.
