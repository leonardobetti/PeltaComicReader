# Android APK Build Guide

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

### Unsigned/Development Release:
```bash
cd apps/tauri
bun run tauri android build
```

The unsigned release APK will be located at:
```
apps/tauri/src-tauri/gen/android/app/build/outputs/apk/release/app-release-unsigned.apk
```

## Code Signing (TODO)

> **Note:** Leonardo to complete signing setup

Android APKs must be signed before installation. For sideload distribution:

### Option 1: Debug Keystore (Development Only)
The debug keystore at `~/.android/debug.keystore` is automatically used for debug builds. This is suitable for testing only.

### Option 2: Release Keystore (Recommended)
1. Generate a release keystore:
   ```bash
   keytool -genkey -v -keystore pelta-release.keystore -alias pelta -keyalg RSA -keysize 2048 -validity 10000
   ```
   
2. Store keystore credentials securely (NOT in git)

3. Sign the APK:
   ```bash
   jarsigner -verbose -sigalg SHA256withRSA -digestalg SHA-256 \
     -keystore pelta-release.keystore \
     app-release-unsigned.apk pelta
   ```

4. Zipalign the signed APK:
   ```bash
   zipalign -v 4 app-release-unsigned.apk pelta-comic-reader.apk
   ```

### Signing Configuration (TODO)
Add keystore path and credentials to `src-tauri/gen/android/key.properties`:
```properties
storeFile=/path/to/pelta-release.keystore
storePassword=****
keyAlias=pelta
keyPassword=****
```

Never commit `key.properties` or the keystore file to git.

## Verification (TODO)

### Hash Verification
Generate SHA-256 hash of the APK:
```bash
sha256sum pelta-comic-reader.apk
```

### PGP Signature (Optional)
Sign the APK hash with GPG:
```bash
gpg --armor --detach-sign pelta-comic-reader.apk
```

## Distribution

The signed APK can be distributed via:
- Direct download from website
- GitHub Releases
- Self-hosted distribution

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
