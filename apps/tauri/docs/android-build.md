# Android APK Build Guide

> **Status (2026-09-11): BLOCKED on Fairphone 6 / Android 16**
>
> Sideload APK builds and packaging work (aarch64, Pelta icons, `libc++_shared`
> for UnRAR). On device the app still dies before the home UI with:
>
> `SIGSEGV` null deref in `Java_…_Rust_wryCreate` (Tauri/wry WebView bootstrap).
>
> Reproduced on Fairphone 6 (`arm64-v8a`, Android 16 / API 36) for both release
> and debug (so not ProGuard-only). Desktop/web are unchanged and remain the
> supported products. Android is paused until wry/tao (or an alternate Android
> shell) works on Android 16 — see PR #4.

This guide covers building the Pelta Comic Reader Android APK for sideloading (not Play Store distribution).

## Prerequisites

### System Requirements
- Linux, macOS, or Windows with WSL2
- [Bun](https://bun.sh/) installed
- [Rust](https://rustup.rs/) toolchain
- Java Development Kit (JDK) 17 or higher
- Android SDK with:
  - Android Platform 33 (API 33) or higher
  - Android SDK Build-Tools
  - Android NDK

### Installing Android SDK

1. **Download Android Command Line Tools:**
   - Visit https://developer.android.com/studio#command-line-tools-only
   - Download the command line tools for your platform

2. **Set up Android SDK:**
   ```bash
   # Extract command line tools
   mkdir -p ~/android-sdk/cmdline-tools/latest
   unzip commandlinetools-*.zip -d ~/android-sdk/cmdline-tools/latest
   
   # Set environment variables (add to ~/.bashrc or ~/.zshrc)
   export ANDROID_HOME=$HOME/android-sdk
   export PATH=$ANDROID_HOME/cmdline-tools/latest/bin:$PATH
   export PATH=$ANDROID_HOME/platform-tools:$PATH
   
   # Accept licenses
   sdkmanager --licenses
   
   # Install required packages
   sdkmanager "platform-tools" "platforms;android-33" "build-tools;33.0.0" "ndk;25.2.9519653"
   ```

3. **Add Rust Android targets:**
   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   ```

## Initialize Android Project

From the repository root:

```bash
cd apps/tauri
bun run tauri android init
```

This creates the Android project structure in `src-tauri/gen/android/`.

## Development Build

### Run on emulator or device:
```bash
cd apps/tauri
bun run tauri android dev
```

This builds and deploys to a connected device or running emulator.

### Debug APK:
```bash
cd apps/tauri
bun run tauri android build --debug
```

The debug APK will be located at:
```
apps/tauri/src-tauri/gen/android/app/build/outputs/apk/debug/app-debug.apk
```

## Release Build

Default builds target **aarch64 only** (real phones). That is ~4× faster than
building every ABI. Use `android:build:all-abi` only when you need emulators /
older 32-bit devices.

```bash
cd apps/tauri
bun run android:build          # aarch64 release (unsigned)
bun run android:build:all-abi  # all ABIs (slow)
```

Unsigned release APK (path varies slightly by ABI mode):
```
apps/tauri/src-tauri/gen/android/app/build/outputs/apk/**/release/*-unsigned.apk
```

## Code Signing

Release material lives **outside the repo** in `~/.pelta-release/`:

| File | Purpose |
|------|---------|
| `pelta-release.keystore` | Android APK signing keystore (alias `pelta`) |
| `keystore.pass` | Keystore password |
| `gnupg/` | Pelta release PGP keyring |
| `gpg.pass` | PGP passphrase |
| `dist/` | Signed APK + checksums + `.asc` signatures |

Never commit the keystore, passwords, or private PGP key.

```bash
cd apps/tauri
bun run android:sign   # signs default unsigned APK → ~/.pelta-release/dist/
# or:
bun run android:sign /path/to/app-*-release-unsigned.apk
```

Public verification material (safe to commit):
```
apps/tauri/docs/keys/pelta-release-public.asc
apps/tauri/docs/keys/pelta-release-fingerprint.txt
```

Fingerprint: `5C6E7023A6ABFA8EF3907DCBBDFC217E18C3628E`

## Verification

```bash
# Hash
shasum -a 256 -c SHA256SUMS.txt

# Import Pelta public key, then check signatures
gpg --import apps/tauri/docs/keys/pelta-release-public.asc
gpg --verify pelta-comic-reader-0.1.4.apk.asc pelta-comic-reader-0.1.4.apk
gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt
```

## Distribution

The signed APK can be distributed via:
- Direct download from website
- GitHub Releases
- Self-hosted distribution

Ship together: `.apk` + `SHA256SUMS.txt` + both `.asc` files + the public key.

Users can install by:
1. Enabling "Install from Unknown Sources" in Android settings
2. Downloading the APK to their device
3. Opening the APK file to install

## Troubleshooting

### Build fails with "Android SDK not found"
Ensure `ANDROID_HOME` environment variable is set and points to your Android SDK directory.

### NDK not found
Install NDK via sdkmanager: `sdkmanager "ndk;25.2.9519653"`

### Gradle build fails
Try cleaning the build:
```bash
cd src-tauri/gen/android
./gradlew clean
```

### `unrar-ng-sys` / `lutimes` compile error
Android NDK builds of UnRAR can fail with `use of undeclared identifier 'lutimes'`.
The `android:*` npm scripts run through `scripts/run-android.mjs`, which sets
`CXXFLAGS_*_android=-Dlutimes=utimes` so the vendored UnRAR sources compile.
Prefer those scripts over calling `tauri android build` directly.

### Device not detected
Ensure USB debugging is enabled on your Android device and drivers are installed.

## CI/CD

A GitHub Actions workflow can automate Android builds. Example workflow:

```yaml
name: Build Android APK

on:
  push:
    branches: [feature/android-apk]
  pull_request:
    branches: [main]

jobs:
  android:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      
      - name: Setup Bun
        uses: oven-sh/setup-bun@v1
        
      - name: Setup Android SDK
        uses: android-actions/setup-android@v3
        
      - name: Setup Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: aarch64-linux-android,armv7-linux-androideabi
      
      - name: Install dependencies
        run: bun install
        
      - name: Build debug APK
        working-directory: apps/tauri
        run: bun run tauri android build --debug
        
      - name: Upload APK artifact
        uses: actions/upload-artifact@v4
        with:
          name: pelta-android-debug
          path: apps/tauri/src-tauri/gen/android/app/build/outputs/apk/debug/*.apk
```

Note: Release builds with signing require secure secret management for keystores and passwords.

## Android-Specific Notes

### File Opening
Android uses Storage Access Framework (SAF) instead of traditional file dialogs. The `@tauri-apps/plugin-dialog` handles this automatically on Android, presenting the system file picker.

Users can:
1. Tap "Open comic" → system file picker appears
2. Browse to .cbr, .cbz, .cbt, or .pdf files
3. Grant access → app reads the file via content URI

No special storage permissions required — SAF access is granted per-file by the user.

### Permissions
Tauri generates the AndroidManifest during `tauri android init`. The manifest will include:
- **VIBRATE** (optional) - for haptic feedback on page turns if using haptics plugin
- **INTERNET** - only if your app loads remote content (not needed for offline comic reader)

**No broad storage permissions needed.** SAF provides scoped file access without `READ_EXTERNAL_STORAGE` or `READ_MEDIA_*` permissions.

### Performance
On Android, image enhancement is disabled to ensure smooth performance on lower-end devices. The reader displays raw comic pages without upscaling or color correction.
