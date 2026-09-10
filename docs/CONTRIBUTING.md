# Contributing to Pelta Comic Reader

Thank you for contributing! This guide helps you make changes without breaking existing behavior.

## Code Style

We use [Biome](https://biomejs.dev/) for formatting and linting. No Prettier, no ESLint.

```bash
# Format code
bun run format

# Check for issues
bun run check
```

**Rules:**
- Let Biome handle formatting (don't fight it)
- Keep code simple and readable
- Sparse comments: **why**, not **what**
- No comment walls — code should be self-documenting

## Architecture Boundaries

### Platform Separation
- **Desktop-only**: Drag-and-drop, window controls
- **Mobile-only**: Haptics, SAF file picker
- **All platforms**: File reading, page display, navigation

Use `platform.js` helpers (`isLinux()`, `isAndroid()`, `isMobile()`) to branch behavior.

### App Separation
- **apps/tauri**: Desktop + Android app (Tauri + Rust + Vite)
- **apps/web**: Browser reader (standalone, no Tauri)
- **apps/site**: Landing page (marketing, no reader logic)

Changes in one app **must not** affect others. Shared code goes in `packages/` (when needed).

### Frontend/Backend (Tauri)
- **Frontend** (JS): UI, navigation, enhancement
- **Backend** (Rust): Archive extraction, image processing
- **IPC**: `invoke("command", args)` from frontend → Rust command

Don't leak backend details into frontend (e.g., archive format specifics). Keep IPC surface clean.

## Adding Features

### New Archive Format
1. Add detection in `src-tauri/src/comic.rs`
2. Implement extraction logic
3. Update `IMAGE_EXTS` if needed
4. Test with sample files on all platforms

### New UI Control
1. Add HTML in `src/index.html`
2. Wire event in `src/main.js`
3. Style in `src/styles.css`
4. Test keyboard/mouse/touch

### Platform-Specific Behavior
1. Add detection in `src/platform.js` if new platform
2. Branch in `main.js` or relevant module
3. Document platform differences in `MODULES.md`
4. Test on target platform

### Performance Optimization
- Profile first (don't guess)
- Optimize Rust side for extraction/processing
- Adjust cache limits in `main.js` for memory/speed tradeoff
- Test with large files (>100MB, >500 pages)

## Testing

### Before Submitting
- [ ] Format: `bun run format`
- [ ] Check: `bun run check`
- [ ] Desktop build: `bun run build:tauri`
- [ ] Test on target platforms (macOS, Windows, Linux, Android)
- [ ] Verify other apps unchanged: `bun run build:web`, `bun run build:site`

### Manual Test Cases
1. **Open files**: .cbr, .cbz, .cbt, .pdf
2. **Navigate**: next/prev, scrubber, keyboard
3. **Zoom**: pinch, wheel, double-tap
4. **Fullscreen**: enter/exit
5. **Platform-specific**: drag-drop (desktop), file picker (Android)

### Edge Cases
- Very large files (>1GB)
- Many pages (>1000)
- Unusual aspect ratios (tall, wide)
- PDFs with embedded fonts
- Archives with non-image files

## Platform Testing

### Desktop
- **macOS**: Test enhancement pipeline, drag-drop
- **Windows**: Test Edge WebView2 compatibility
- **Linux**: Test WebKitGTK (no enhancement), AppImage

### Android
See [apps/tauri/docs/android-build.md](../apps/tauri/docs/android-build.md) for setup.

- Test file picker (SAF)
- Test touch gestures
- Test on low-end device (performance)
- Test on notched device (safe areas)

## Documentation

### When to Update Docs
- New module → add to `MODULES.md`
- New platform behavior → update `ARCHITECTURE.md`
- New build step → update app README
- Breaking change → update all relevant docs

### Doc Style
- Clear, concise
- Code examples where helpful
- Link between related docs
- Keep in sync with code

## Commit Messages

```
feat: add support for .cb7 archives
fix: prevent crash on corrupt ZIP files
docs: update Android build prerequisites
refactor: extract page cache into module
perf: optimize Lanczos downscaling
```

Format: `type: description`

**Types**: feat, fix, docs, refactor, perf, test, chore

## Pull Requests

### PR Checklist
- [ ] Clear description of changes
- [ ] Tests pass (manual for now)
- [ ] Docs updated if needed
- [ ] No desktop breakage (Linux, macOS, Windows)
- [ ] Android works if touching mobile code
- [ ] Web/site unchanged if not touching them

### PR Size
- Small PRs → faster review
- One feature per PR
- Extract refactors into separate PRs

## Android Build (Maintainers)

### First-Time Setup
1. Install Android SDK and NDK
2. Set `ANDROID_HOME` environment variable
3. Run `cd apps/tauri && bun run android:init`
4. Generate release keystore (see [android-build.md](../apps/tauri/docs/android-build.md))

### Release Process
1. Bump version in `tauri.conf.json` and `Cargo.toml`
2. Build release APK: `bun run android:build`
3. Sign APK with release keystore
4. Generate SHA-256 hash
5. Upload to GitHub Releases with hash
6. Update website download link

## Getting Help

- **Issues**: Open an issue for bugs or feature requests
- **Discussions**: Ask questions in GitHub Discussions
- **Architecture**: Read [ARCHITECTURE.md](./ARCHITECTURE.md)
- **Modules**: See [apps/tauri/docs/MODULES.md](../apps/tauri/docs/MODULES.md)

## Code of Conduct

Be respectful. Be constructive. Help others learn.
