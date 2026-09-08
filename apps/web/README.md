# Pelta Comic Reader — Web

Browser-based comic reader. No installation required — drag and drop a comic file to read.

## Features

- Drag-and-drop or file picker
- Formats: **CBR/RAR, CBZ/ZIP, PDF** (all working)
- Keyboard navigation (arrow keys, Escape to close)
- Natural sort for archive page order
- Filters junk files (`__MACOSX`, hidden files)
- No server required — runs entirely in the browser

## Archive Support

**CBR/RAR extraction** uses [libarchive.js](https://github.com/nika-begiashvili/libarchivejs) (WASM, supports RAR v4/v5).

- **License:** libarchive.js is MIT licensed; the underlying libarchive library is BSD-licensed
- Archives are extracted client-side in the browser
- Password-protected archives are not supported

**CBZ/ZIP** uses jszip (MIT licensed)

**PDF** uses pdf.js (Apache 2.0 licensed)

## Development

```bash
bun run dev
```

Opens at [http://localhost:3000](http://localhost:3000)

## Build

```bash
bun run build
```

Static output in `dist/` (includes libarchive.js WASM and worker files)

## Testing with CBR

To test CBR support:
1. Run `bun run dev` or `bun run build && bun run preview`
2. Drag and drop a `.cbr` or `.rar` comic file
3. Pages should load in natural sort order

## TODO

- [ ] Smart upscaling filter
- [ ] Auto contrast / tint correction
- [ ] Page matte color matching
- [ ] Pinch-zoom support
- [ ] Settings persistence (contrast, scaling preferences)
- [ ] Share reader UI components with desktop app via `packages/reader-ui`
