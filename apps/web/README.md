# Pelta Comic Reader — Web

Browser-based comic reader with the same home + reading UI as the desktop app. No installation required — drag and drop a comic file to read.

## Features

- Same layout as the Tauri app (home card, glass reader chrome, matte background)
- Drag-and-drop or file picker
- Formats: **CBR/RAR, CBZ/ZIP, CBT/TAR, PDF**
- Smart upscaling + auto contrast / tint correction
- Page matte sampled from each page’s border
- Pinch-zoom, swipe / hotspot page turns, fullscreen
- Keyboard navigation (arrows, Space, Esc, F, H)
- Natural sort for archive page order
- Client-side extraction only (no server)

## Archive support

**CBR/RAR** uses [libarchive.js](https://github.com/nika-begiashvili/libarchivejs) (WASM). Worker + WASM live under `public/vendor/libarchive/`.

**CBZ/ZIP** uses jszip. **PDF** uses pdf.js (lazy page render + same enhance pipeline).

## Development

From the monorepo root:

```bash
bun install
cd apps/web && bun run dev
```

Opens at [http://localhost:3000](http://localhost:3000)

## Build

```bash
cd apps/web && bun run build
```

Static output in `dist/` (includes vendored libarchive worker/WASM).
