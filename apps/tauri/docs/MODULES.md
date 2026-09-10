# Module Map — apps/tauri

This document describes the responsibility and public surface of each module in the Tauri comic reader.

## Frontend JavaScript Modules

### main.js
**Entry point and orchestrator.** Owns the reading session state, page navigation, UI wiring, and coordinates all other modules. Handles file opening, drag-and-drop, page loading/caching, and reader chrome (toolbar, dock, fullscreen).

**Key state:**
- `comic` — current comic metadata and format
- `currentPage` — page index
- `blobUrls` — page cache (index → blob URL)

**Key functions:**
- `openComicPath(path)` — open a comic file (PDF or archive)
- `showPage(index)` — load and display a page
- `nextPage()` / `prevPage()` — navigation
- `pickComic()` — open file dialog

### platform.js
**Platform detection helpers.** Provides `isLinux()`, `isAndroid()`, `isMobile()` for branching platform-specific behavior. Caches results after first check.

**Public API:**
- `isLinux()` → `Promise<boolean>`
- `isAndroid()` → `Promise<boolean>`
- `isMobile()` → `Promise<boolean>`

Used to disable enhancement on Linux/Android, hide drag-and-drop on mobile, and adapt UI for touch.

### page-enhance.js
**Image enhancement pipeline.** Smart upscaling (Lanczos resampling) for low-res scans and auto contrast/tint correction for yellowed paper. Returns enhanced blob URL.

**Public API:**
- `enhancePage(img | canvas)` → `Promise<string>` (blob URL)

**Disabled on:** Linux and Android (WebKitGTK/Android WebView canvas issues).

### page-matte.js
**Page background color matching.** Samples border pixels to determine page edge color, then applies matching background to the reader. Makes white/cream pages feel cohesive.

**Public API:**
- `samplePageMatte(img)` → `{r, g, b, hex, luminance}`
- `DEFAULT_READER_MATTE` — fallback dark gray

**Fixed white on:** Linux and Android (sampling unreliable).

### zoom.js
**Pinch-zoom and pan.** Creates a zoomable viewport around the page image. Handles touch gestures, mouse wheel zoom, and pan constraints.

**Public API:**
- `createPageZoom(stage, surface, options)` → zoom controller

**Methods:**
- `reset()` — zoom to fit
- `isZoomed()` → `boolean`

### feedback.js
**Haptic feedback.** Triggers vibration on page turns (Android/iOS only via `@tauri-apps/plugin-haptics`).

**Public API:**
- `pageTurnFeedback(direction)` — "next" or "prev"

**Platforms:** Android and iOS (no-op on desktop).

### icons.js
**Icon rendering.** Inline SVG icons from Tabler Icons. Returns render functions that produce SVG strings.

**Public API:**
- `icons` — map of icon name → render function
- `icons.home(size)` → SVG string
- `icons.chevronLeft(size)` → SVG string
- etc.

### pdf-comic.js
**PDF rendering.** Lazy-loaded module (only imported when opening a PDF). Wraps `pdfjs-dist` to render PDF pages to canvas.

**Public API:**
- `openPdfDocument(bytes)` → `Promise<{pageCount}>`
- `renderPdfPage(index)` → `Promise<canvas>`
- `closePdfDocument()` → `Promise<void>`

**Note:** PDF.js worker runs in background. Large PDFs may take time to parse.

## Rust Backend Modules

### src-tauri/src/comic.rs
**Archive extraction and session management.** Opens CBR/CBZ/CBT archives, lists image entries, extracts page bytes. Maintains global `COMIC_SESSION` state.

**Public commands (invoked from JS):**
- `open_comic(path)` → `ComicInfo {title, page_count}`
- `get_page(index)` → `Vec<u8>` (JPEG/PNG bytes)
- `get_pages(indices)` → `Vec<PageBytes>` (batch fetch for prefetch)
- `close_comic()` → clear session

**Internal:**
- Natural sort for page order (handles "page1.jpg", "page10.jpg" correctly)
- Filters non-image entries
- Caches open archive handle for fast extraction

### src-tauri/src/downscale.rs
**Lanczos3 image downscaling.** Checks if page dimensions exceed reasonable limits (e.g., 4000×4000 px) and downscales to prevent WebView memory issues.

**Public API:**
- `maybe_downscale_page(bytes)` → `Vec<u8>`

**Why:** Some scans are 10,000px wide. Rendering these in a WebView can crash or slow down. We downscale server-side before sending to frontend.

### src-tauri/src/main.rs
**Tauri app entry point.** Registers Rust commands, initializes plugins, starts the WebView.

**Setup:**
- Registers `comic.rs` commands
- Registers `read_file_bytes` helper (for PDF opening)
- Configures Tauri plugins (dialog, os, opener, haptics)

### src-tauri/src/lib.rs
**Library entry for mobile.** Re-exports `main.rs` setup for iOS/Android builds.

## Module Boundaries

### Frontend ↔ Backend (Tauri IPC)
Frontend calls backend via `invoke("command_name", { args })`. Backend returns serialized data (JSON).

**Commands:**
- Archive operations: `open_comic`, `get_page`, `get_pages`, `close_comic`
- File system: `read_file_bytes` (used for PDF)

### Frontend Modules
- **main.js** orchestrates, owns state
- **Other modules** are stateless helpers (except zoom, which maintains gesture state)
- **PDF module** lazy-loaded on demand

### Platform Isolation
- `platform.js` is the **only** source of OS detection
- Enhancement/matte modules check platform via `platform.js`
- main.js checks platform for drag-drop and UI adaptation

## Adding Features

### New Image Format
1. Add extraction logic in `comic.rs` (detect and extract)
2. Update `IMAGE_EXTS` constant
3. Test with sample file

### New UI Control
1. Add HTML element in `index.html`
2. Wire event handler in `main.js`
3. Update styles in `styles.css`

### New Platform
1. Add detection in `platform.js`
2. Branch behavior in `main.js` (e.g., disable drag-drop)
3. Update enhancement/matte logic if needed

### Performance Optimization
- **Rust side**: Optimize extraction in `comic.rs` or downscaling in `downscale.rs`
- **Frontend side**: Adjust prefetch window (PREFETCH_AHEAD) or cache limits (KEEP_BEHIND) in `main.js`

## Testing

### Manual Testing
1. **Archive formats**: Test .cbr, .cbz, .cbt with various internal structures
2. **PDF**: Test single-page and multi-page PDFs
3. **Platforms**: Test on macOS, Windows, Linux, Android
4. **Edge cases**: Large files (>1GB), many pages (>1000), unusual aspect ratios

### Automated Testing
Currently manual. Future: add unit tests for:
- Natural sort algorithm
- Page extraction logic
- Enhancement algorithms

## Performance Notes

### Prefetch Strategy
`main.js` prefetches pages ahead (PREFETCH_AHEAD = 5) and keeps recent pages behind (KEEP_BEHIND = 2). Balances responsiveness vs memory.

### Batch Extraction
`get_pages(indices)` extracts multiple pages in one Rust call. Reduces IPC overhead for prefetch.

### Enhancement Pipeline
Expensive on CPU. Disabled on Linux/Android to ensure smooth page turns. Desktop gets enhancement because users expect quality over speed.

### Blob URL Management
Enhanced pages are stored as blob URLs. Revoked when out of cache window to prevent memory leaks.
