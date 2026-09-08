# Pelta Comic Reader — Web

Browser-based comic reader. No installation required — drag and drop a comic file to read.

## Features

- Drag-and-drop or file picker
- Formats: CBZ/ZIP, PDF
- CBR support: **planned** (requires wasm unrar or libarchive.js integration)
- Keyboard navigation (arrow keys, Escape to close)
- No server required — runs entirely in the browser

## Development

```bash
bun run dev
```

Opens at [http://localhost:3000](http://localhost:3000)

## Build

```bash
bun run build
```

Static output in `dist/`

## TODO

- [ ] Wire up CBR/RAR support via wasm (libarchive.js or unrar-wasm)
- [ ] Smart upscaling filter
- [ ] Auto contrast / tint correction
- [ ] Page matte color matching
- [ ] Pinch-zoom support
- [ ] Settings persistence (contrast, scaling preferences)
- [ ] Share reader UI components with desktop app via `packages/reader-ui`
