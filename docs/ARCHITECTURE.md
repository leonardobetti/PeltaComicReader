# Pelta Comic Reader Architecture

This document explains the monorepo structure, data flow, platform differences, and where to make changes.

## Monorepo Structure

```
/
├── apps/
│   ├── tauri/         # Native desktop + Android app (Tauri 2 + Vite)
│   ├── web/           # Browser reader (vanilla web app)
│   └── site/          # Landing page (Astro + Tailwind)
├── packages/          # Reserved for future shared code
└── docs/              # Architecture, build guides, maintenance
```

### apps/tauri — Desktop & Android

Native application built with Tauri 2. Uses the system WebView (WebKitGTK on Linux, WKWebView on macOS, Edge WebView2 on Windows, Android WebView on Android).

- **Frontend**: Vite + vanilla JavaScript
- **Backend**: Rust (archive extraction, image processing)
- **Platforms**: macOS, Windows, Linux, Android (sideload APK)

### apps/web — Browser Reader

Standalone web app that runs entirely in the browser. Drag-and-drop a comic file to read. No backend, no server.

- **Stack**: Vanilla HTML/CSS/JS
- **Extraction**: Browser-based (zip, rar via wasm, tar)
- **Platform**: Any modern browser

### apps/site — Landing Page

Marketing site for Pelta Comic Reader. Static site deployed to Netlify.

- **Stack**: Astro, Tailwind CSS, Motion
- **Purpose**: Product landing, download links, docs

### packages/ — Reserved

Future home for shared UI components between `tauri` and `web` (e.g., reader controls, page display logic). Currently empty.

## Data Flow: Opening & Reading Comics

### Desktop (Tauri)

```
User opens file
  ↓
File dialog or drag-and-drop → Rust receives path
  ↓
Rust: open_comic(path) → detect archive type (CBR/CBZ/CBT/PDF)
  ↓
Rust: extract page list → natural sort → return ComicInfo
  ↓
JavaScript: receives {title, pageCount} → show reader UI
  ↓
User navigates → JavaScript: get_page(index)
  ↓
Rust: extract page bytes → downscale if needed → return Uint8Array
  ↓
JavaScript: enhancement pipeline (upscale/contrast) → display
```

**Key files:**
- `apps/tauri/src/main.js` — orchestrates UI, navigation, loading
- `apps/tauri/src-tauri/src/comic.rs` — Rust archive extraction
- `apps/tauri/src/page-enhance.js` — image enhancement (smart upscale, auto contrast)

### Android (Tauri Mobile)

Same Rust/JS flow as desktop, with differences:

1. **File opening**: Storage Access Framework via `@tauri-apps/plugin-dialog` (no drag-and-drop)
2. **Enhancement**: Disabled on Android for performance (raw pages only)
3. **UI**: Mobile-optimized (touch targets, no desktop chrome)

### Web (Browser)

```
User drag-and-drops file
  ↓
Browser: File API → read as ArrayBuffer
  ↓
JavaScript: unzip/unrar/untar → extract page list
  ↓
JavaScript: natural sort → show reader UI
  ↓
User navigates → extract page bytes → enhancement → display
```

No Rust backend. All extraction happens in JavaScript using browser APIs and wasm libraries.

## Platform Differences

| Feature | macOS/Windows | Linux | Android | Web |
|---------|---------------|-------|---------|-----|
| **File opening** | Drag-drop + dialog | Drag-drop + dialog | Dialog only (SAF) | Drag-drop only |
| **Archive extraction** | Rust (fast) | Rust (fast) | Rust (fast) | JS/wasm (slower) |
| **Image enhancement** | ✅ Full pipeline | ❌ Disabled | ❌ Disabled | ✅ Full pipeline |
| **Page matte** | Sampled from page | Fixed white | Fixed white | Sampled from page |
| **Haptic feedback** | ❌ No | ❌ No | ✅ Optional | ❌ No |

### Why Enhancement is Disabled on Linux/Android

WebKitGTK (Linux) and Android WebView have canvas rendering quirks that cause issues with the enhancement pipeline (Lanczos scaling, contrast adjustment). These platforms display raw pages to ensure reliability.

macOS (WKWebView) and Windows (Edge WebView2) handle canvas operations reliably, so they get the full enhancement.

### Why Fixed White Matte on Linux/Android

The page matte samples border pixels to match the page background. WebKitGTK and Android WebView can fail this sampling step, so they use a fixed white background instead.

## Where to Change What

### Reader UI (navigation, controls, chrome)
**File**: `apps/tauri/src/main.js`

Add UI controls, change keyboard shortcuts, modify page navigation logic.

### Rust Archive Extraction
**Files**: `apps/tauri/src-tauri/src/comic.rs`, `downscale.rs`

Support new archive formats, change image processing, add metadata extraction.

### Image Enhancement (upscale, contrast)
**Files**: `apps/tauri/src/page-enhance.js`, `page-matte.js`

Tweak enhancement algorithms, change color correction, modify matte sampling.

### Platform Detection
**File**: `apps/tauri/src/platform.js`

Detect OS/platform for behavior branching (Linux, Android, mobile detection).

### Desktop Build/Release
**Files**: `apps/tauri/src-tauri/tauri.conf.json`, `.github/workflows/`

Change bundle targets, update icons, modify build scripts, release automation.

### Android Sideload
**Files**: `apps/tauri/docs/android-build.md`, `tauri.conf.json`

See [Android build guide](../apps/tauri/docs/android-build.md) for SDK setup, signing, and APK builds.

### Web App
**Directory**: `apps/web/`

Standalone web reader. Changes here don't affect Tauri app.

### Landing Site
**Directory**: `apps/site/`

Marketing site. Independent of reader apps.

## Key Dependencies

### Tauri App
- **Tauri 2**: Cross-platform desktop + mobile framework
- **Vite**: Frontend build tool
- **Rust crates**: `zip`, `tar`, `unrar-ng`, `image` (for archive extraction and processing)
- **Tauri plugins**: `dialog`, `os`, `opener`, `haptics`

### Web App
- **Vite**: Build tool
- Browser APIs for file handling

### Landing Site
- **Astro**: Static site generator
- **Tailwind CSS**: Styling
- **Motion**: Animations

## Development

### Prerequisites
- [Bun](https://bun.sh/) for package management
- [Rust](https://rustup.rs/) + Tauri [prerequisites](https://tauri.app/start/prerequisites/) for desktop app
- Android SDK + NDK for Android builds (see [android-build.md](../apps/tauri/docs/android-build.md))

### Quick Start
```bash
# Install dependencies
bun install

# Run desktop app
bun run dev:tauri

# Run web app
bun run dev:web

# Run landing site
bun run dev:site
```

### Build
```bash
# Desktop
bun run build:tauri

# Android (requires SDK)
cd apps/tauri
bun run android:init    # First time only
bun run android:build:debug

# Web
bun run build:web

# Site
bun run build:site
```

## Architecture Decisions

### Why Tauri?
Small bundle size (uses system WebView), Rust performance for archive extraction, cross-platform with one codebase.

### Why Separate Web App?
Zero-install option for users who want browser-based reading without downloading an app.

### Why Monorepo?
Shared build scripts, single dependency tree, easier maintenance. Prepared for future shared components between apps.

### Why No Library Management?
Focus on reading, not organizing. Each file opens independently. Simple, fast, no database.

### Why Offline-First?
No server, no sync, no login. Works on a plane, on a submarine, in a zombie apocalypse.

## Future Architecture

### Shared Components (`packages/`)
When UI patterns stabilize, extract shared components:
- Reader controls (next/prev, scrubber)
- Page display logic
- Zoom/pinch handling

These would be consumed by both `apps/tauri` and `apps/web`.

### iOS Support
Tauri 2 supports iOS. Same architecture as Android: mobile UI, SAF file opening, no enhancement.

### Plugin System (Maybe)
Allow custom image filters or archive format handlers. Would need careful sandboxing.

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for:
- Code style (Biome, no Prettier)
- Platform boundaries to respect
- How to add features without breaking existing behavior
- Testing guidelines
