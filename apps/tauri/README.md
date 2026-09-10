# Pelta Comic Reader — Desktop & Android

Native application built with Tauri 2. Reads CBR, CBZ, CBT, and PDF comics with smart upscaling and auto contrast correction.

## Quick Start

```bash
# Install dependencies (from repo root)
bun install

# Development
bun run tauri:dev

# Build desktop
bun run tauri:build

# Android (requires Android SDK)
bun run android:init        # First time
bun run android:build:debug
```

## Structure

```
apps/tauri/
├── src/                    # Frontend (Vite + vanilla JS)
│   ├── main.js            # Entry point, orchestrator
│   ├── platform.js        # OS detection
│   ├── page-enhance.js    # Image enhancement
│   ├── page-matte.js      # Background matching
│   ├── zoom.js            # Pinch-zoom
│   ├── feedback.js        # Haptic feedback
│   ├── icons.js           # SVG icons
│   ├── pdf-comic.js       # PDF rendering
│   └── styles.css         # Global styles
├── src-tauri/             # Backend (Rust)
│   ├── src/
│   │   ├── comic.rs       # Archive extraction
│   │   ├── downscale.rs   # Image resizing
│   │   ├── main.rs        # Tauri entry point
│   │   └── lib.rs         # Mobile library
│   ├── icons/             # App icons
│   └── tauri.conf.json    # Tauri config
├── docs/
│   ├── MODULES.md         # Module documentation
│   └── android-build.md   # Android setup guide
└── package.json
```

## Key Concepts

### File Opening
- **Desktop**: Drag-and-drop or file dialog
- **Android**: File dialog (Storage Access Framework)

### Archive Extraction
Rust backend extracts pages from CBR/CBZ/CBT archives. Natural sort ensures correct page order.

### Image Enhancement
Smart upscaling (Lanczos3) and auto contrast/tint correction. Disabled on Linux/Android for performance.

### Page Caching
Prefetches 5 pages ahead, keeps 2 pages behind. Blob URLs revoked outside cache window.

## Scripts

```bash
# Development
bun run dev              # Vite dev server
bun run tauri:dev        # Full Tauri dev (opens app)

# Build
bun run build            # Vite build
bun run tauri:build      # Desktop bundle

# Android
bun run android:init     # Generate Android project
bun run android:dev      # Run on device/emulator
bun run android:build    # Build APK

# Tools
bun run icons:app        # Regenerate app icons
```

## Platform Differences

| Feature | macOS/Windows | Linux | Android |
|---------|---------------|-------|---------|
| Enhancement | ✅ | ❌ | ❌ |
| Page matte | Sampled | Fixed white | Fixed white |
| Drag-drop | ✅ | ✅ | ❌ |
| Haptics | ❌ | ❌ | ✅ |

See [MODULES.md](docs/MODULES.md) for detailed module documentation.

## Android

Building for Android requires Android SDK and NDK. See [android-build.md](docs/android-build.md) for:
- SDK/NDK setup
- Build commands
- Signing configuration
- Troubleshooting

## Adding Features

1. **UI changes**: Edit `src/main.js` and `src/styles.css`
2. **Archive formats**: Add logic in `src-tauri/src/comic.rs`
3. **Enhancement**: Modify `src/page-enhance.js` or `src/page-matte.js`
4. **Platform behavior**: Use `src/platform.js` helpers

## Dependencies

### Frontend
- Vite 8.x — build tool
- PDF.js 6.x — PDF rendering
- Tauri API 2.x — native bindings

### Backend (Rust)
- `tauri` 2.x — framework
- `zip` 8.x — ZIP/CBZ extraction
- `unrar-ng` 0.7.x — RAR/CBR extraction
- `tar` 0.4.x — TAR/CBT extraction
- `image` 0.25.x — image processing

### Plugins
- `@tauri-apps/plugin-dialog` — file picker
- `@tauri-apps/plugin-os` — OS detection
- `@tauri-apps/plugin-opener` — external links
- `@tauri-apps/plugin-haptics` — vibration

## Troubleshooting

### Build fails on Linux
Install Tauri prerequisites:
```bash
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential curl wget file \
  libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

### Android build fails
Ensure `ANDROID_HOME` is set and SDK/NDK are installed. See [android-build.md](docs/android-build.md).

### Enhancement looks wrong
Check platform — enhancement is disabled on Linux/Android. Test on macOS or Windows.

## Contributing

See [../../docs/CONTRIBUTING.md](../../docs/CONTRIBUTING.md) for code style, architecture boundaries, and maintenance guidelines.
