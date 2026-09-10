# Android Implementation Summary

## Overview
Android support has been implemented for Pelta Comic Reader as a sideload APK (not Play Store). All changes are on branch `feature/android-apk` and PR #4.

## What Was Implemented

### 1. Tauri Android Configuration
- ✅ **tauri.conf.json**: Added Android bundle config (minSdkVersion 24, versionCode 1)
- ✅ **Cargo.toml**: Added JNI dependency for Android target
- ✅ **AndroidManifest.xml**: Placeholder with storage permissions, vibrate, and file associations for .cbr/.cbz/.pdf
- ✅ **package.json**: Added Android build scripts

### 2. Mobile-Optimized UI
- ✅ **Platform detection**: Added `isAndroid()` and `isMobile()` to detect mobile platforms
- ✅ **Drag-and-drop**: Disabled on mobile (doesn't work on Android)
- ✅ **Dropzone text**: Changed to "Tap to open" on mobile
- ✅ **Touch targets**: Optimized button sizes for mobile
- ✅ **Small screen CSS**: Hide desktop nav arrows on screens < 640px
- ✅ **Safe areas**: Already supported via CSS variables

### 3. Android-Specific Behavior
- ✅ **File opening**: Uses Tauri dialog plugin (handles SAF automatically on Android)
- ✅ **Image enhancement**: Disabled on Android for performance (raw pages)
- ✅ **Page matte**: Fixed white background on Android (like Linux)
- ✅ **Desktop unchanged**: macOS/Windows keep full enhancement pipeline

### 4. Documentation
- ✅ **android-build.md**: Comprehensive build guide covering:
  - Android SDK/NDK setup
  - Build commands (debug & release)
  - Signing placeholders (TODO for you)
  - CI/CD example
  - Troubleshooting
- ✅ **README.md**: Updated with Android section
- ✅ **.gitignore**: Ignores Android artifacts (.apk, .aab, gen/android/, key.properties)

## What's Left for Leonardo

### 1. Code Signing (REQUIRED for Release)
Currently, release builds produce **unsigned APKs** that can't be installed. You need to:

1. **Generate release keystore:**
   ```bash
   keytool -genkey -v -keystore pelta-release.keystore \
     -alias pelta -keyalg RSA -keysize 2048 -validity 10000
   ```

2. **Store credentials securely:**
   - Create `apps/tauri/src-tauri/gen/android/key.properties`:
     ```properties
     storeFile=/path/to/pelta-release.keystore
     storePassword=YOUR_PASSWORD
     keyAlias=pelta
     keyPassword=YOUR_PASSWORD
     ```
   - ⚠️ **Never commit** `key.properties` or the keystore to git

3. **Configure Gradle signing:**
   - Tauri should handle this automatically once `key.properties` exists
   - Manual fallback: sign with `jarsigner` then `zipalign` (see android-build.md)

### 2. Hash Verification (Optional but Recommended)
For distribution, provide SHA-256 hash:
```bash
sha256sum pelta-comic-reader.apk > pelta-comic-reader.apk.sha256
```

### 3. PGP Signature (Optional)
If you want GPG signatures:
```bash
gpg --armor --detach-sign pelta-comic-reader.apk
```

### 4. First Build Verification
Once Android SDK is set up:

1. **Initialize Android project:**
   ```bash
   cd apps/tauri
   bun run android:init
   ```

2. **Build debug APK:**
   ```bash
   bun run android:build:debug
   ```

3. **Test on device/emulator:**
   ```bash
   bun run android:dev  # Runs on connected device
   ```

4. **Build release APK:**
   ```bash
   bun run android:build
   # Then sign it with your keystore
   ```

## File Changes

### Modified Files:
- `.gitignore` — ignores Android artifacts
- `README.md` — Android build section
- `apps/tauri/package.json` — Android scripts
- `apps/tauri/src-tauri/Cargo.toml` — JNI dependency
- `apps/tauri/src-tauri/tauri.conf.json` — Android config
- `apps/tauri/src/main.js` — mobile detection & UI
- `apps/tauri/src/platform.js` — Android detection helpers
- `apps/tauri/src/styles.css` — mobile CSS

### New Files:
- `apps/tauri/docs/android-build.md` — comprehensive build guide
- `apps/tauri/src-tauri/gen/android/README.md` — placeholder explanation
- `apps/tauri/src-tauri/gen/android/app/src/main/AndroidManifest.xml` — reference manifest

## Testing

### Desktop (Should Be Unchanged) ✅
- [x] macOS drag-and-drop still works
- [x] Windows drag-and-drop still works
- [x] Linux drag-and-drop still works
- [x] Image enhancement on macOS/Windows
- [x] Apps/web and apps/site untouched

### Android (Ready to Test) 🚀
- [ ] File picker opens comic files
- [ ] Touch targets are adequate
- [ ] Page turns with swipe/tap hotspots
- [ ] Safe areas respected on notched devices
- [ ] Performance acceptable with raw pages
- [ ] Haptic feedback on page turns (optional)

## Build Output Locations

After successful builds:

**Debug APK:**
```
apps/tauri/src-tauri/gen/android/app/build/outputs/apk/debug/app-debug.apk
```

**Release APK (unsigned):**
```
apps/tauri/src-tauri/gen/android/app/build/outputs/apk/release/app-release-unsigned.apk
```

**Release APK (signed):**
```
# After signing with your keystore
pelta-comic-reader.apk  # wherever you output it
```

## CI/CD (Optional)

An example GitHub Actions workflow is documented in android-build.md. Key considerations:
- Secrets for keystore and passwords
- Debug APK is easy (no secrets needed)
- Release APK needs secure keystore storage

## Notes

### What Works Without Android SDK
- All code changes compile
- Desktop builds unaffected
- Documentation is complete

### What Requires Android SDK
- `bun run android:init` — generates full Android project
- `bun run android:build` — builds the APK
- `bun run android:dev` — runs on device/emulator

### Design Decisions
1. **Performance over quality**: Android gets raw pages (no enhancement) to ensure smooth reading on lower-end devices
2. **Subtraction first**: Reused existing file-open paths, disabled desktop-only drag-drop
3. **Mobile-first CSS**: Small screens hide desktop nav arrows, rely on swipe/tap
4. **SAF automatic**: Tauri dialog plugin handles Android Storage Access Framework
5. **Sideload only**: No Play Store complexity (signing, listing, releases)

## Next Steps

1. **Set up Android SDK** on your Mac (see android-build.md prerequisites)
2. **Run `android:init`** to generate the project
3. **Build debug APK** and test on a device
4. **Create release keystore** for signed builds
5. **Test on physical Android device** (emulator is fine too)
6. **Verify all features** (file open, page turns, swipe, zoom)
7. **Generate signed APK** for distribution
8. **Provide SHA-256 hash** with the APK download

## Questions?

If anything is unclear or doesn't work:
1. Check android-build.md troubleshooting section
2. Review gen/android/README.md for project structure
3. Check Tauri Android docs: https://tauri.app/start/prerequisites/#android
4. Let me know if you need clarification on any implementation choice

— Agent implementation complete on branch `feature/android-apk` 🚀
