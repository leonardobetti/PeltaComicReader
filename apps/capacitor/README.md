# Pelta Comic Reader — Android (Capacitor)

Android sideload app for Pelta Comic Reader. Uses Capacitor (system WebView + JS bridge) instead of Tauri on Android.

## Why Capacitor (not Tauri)

PR #4 attempted Tauri on Android but hit a fatal SIGSEGV in the Rust wry bridge on Android 16 (Fairphone 6). Capacitor uses standard Android WebView + Java/Kotlin bridge — mature, stable, well-documented.

Desktop (macOS/Windows/Linux) still uses Tauri. This is Android-only.

## Format Support

- **CBZ/ZIP**: JSZip (JavaScript)
- **PDF**: pdf.js (JavaScript)  
- **CBR/RAR**: libarchive.js WASM (offline, no network required)

RAR support runs entirely in WebAssembly — no native UnRAR dependencies, no NDK compilation pain.

## Features

- Offline-first (reads local comics without internet)
- Android SAF file picker (via Capacitor Filesystem plugin)
- Mobile UI (tap zones, swipe navigation)
- Launcher icon from `apps/site/public/icon.svg`
- Skips page enhancement on Android (battery/performance)

## Prerequisites

- Node.js 18+ and npm
- Java JDK 17+ (for Gradle)
- Android SDK (via Android Studio or command-line tools)
- `ANDROID_HOME` environment variable set to your Android SDK location

**Note**: If you get "SDK location not found" error, you need to:
1. Install Android Studio or Android command-line tools
2. Set `ANDROID_HOME` environment variable (e.g., `export ANDROID_HOME=$HOME/Android/Sdk`)
3. Or create `android/local.properties` with: `sdk.dir=/path/to/your/android/sdk`

## Build Sideload APK

```bash
# From this directory (apps/capacitor)

# Install dependencies
npm install

# Build web assets + sync Android
npm run build
npm run cap:sync

# Build debug APK
cd android
./gradlew assembleDebug

# Output: android/app/build/outputs/apk/debug/app-debug.apk
```

Transfer `app-debug.apk` to your Android device and sideload it.

## Release APK (Optional)

For a signed release APK:

1. Create a keystore (keep it safe, never commit it):
   ```bash
   keytool -genkey -v -keystore ~/.pelta-release/pelta.keystore \
     -alias pelta -keyalg RSA -keysize 2048 -validity 10000
   ```

2. Configure signing in `android/app/build.gradle` or via environment variables.

3. Build release APK:
   ```bash
   npm run android:release
   # Output: android/app/build/outputs/apk/release/app-release.apk
   ```

Signing configuration is not included in the repo. Add it to `~/.gradle/gradle.properties` or CI/CD secrets.

## Development

```bash
# Run dev server (web browser preview)
npm run dev

# Open in Android Studio for device testing
npm run cap:open
```

When opened in Android Studio, you can run the app on a connected device or emulator.

## Icon Generation

Android launcher icons are generated from `apps/site/public/icon.svg`:

```bash
npm run generate:icons
```

Generates ic_launcher.png and ic_launcher_round.png for all densities (mdpi, hdpi, xhdpi, xxhdpi, xxxhdpi).

## Tested On

- Fairphone 6 (Android 16) — PENDING device smoke-test by Leonardo
- Emulator (Android 14) — untested yet

## Known Limitations

- 100 MB file size limit (browser memory constraint for archive extraction)
- No Play Store listing (sideload only)
- Fullscreen button hidden on mobile (unreliable API support)

## Relation to PR #4

PR #4 (feature/android-apk) attempted Tauri + wry on Android. SIGSEGV crash blocked it permanently. This PR replaces Tauri with Capacitor on Android only. Desktop apps (macOS/Windows/Linux) remain Tauri-based and are unaffected.
