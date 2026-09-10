# Pelta Comic Reader — Browser

Web-based comic reader. Drag-and-drop a comic file to read instantly. No installation, no server, runs entirely in your browser.

## Quick Start

```bash
# Development
bun run dev:web

# Build
bun run build:web
```

Opens at [http://localhost:3000](http://localhost:3000)

## Structure

```
apps/web/
├── src/
│   ├── main.ts        # Entry point
│   └── styles.css     # Styles
├── public/            # Static assets
├── index.html         # HTML shell
└── vite.config.ts     # Vite config
```

## How It Works

1. User drag-and-drops a comic file (.cbr, .cbz, .cbt, .pdf)
2. Browser File API reads the file
3. JavaScript extracts pages using browser-compatible libraries
4. Pages are displayed with enhancement (upscale, contrast correction)

## Differences from Desktop App

- **Extraction**: JavaScript + WASM (slower than Rust)
- **File access**: Drag-and-drop only (no file dialog)
- **Performance**: Slower on large archives
- **Enhancement**: Same pipeline as desktop (enabled)

All extraction happens in the browser. No data leaves your device.

## Dependencies

- Vite — build tool
- Browser APIs — File, ArrayBuffer, Blob
- Archive libraries — unzip, unrar (WASM), tar parsers

## Contributing

Changes here don't affect the Tauri desktop/Android app. See [../../docs/CONTRIBUTING.md](../../docs/CONTRIBUTING.md) for guidelines.
