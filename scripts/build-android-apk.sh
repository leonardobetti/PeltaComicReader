#!/usr/bin/env bash
# Build a local release Android APK for Pelta Comic Reader.
#
#   bash scripts/build-android-apk.sh
#   bash scripts/build-android-apk.sh --clean
#
# Steps:
#   1. Cross-compile libpelta_mobile_ffi.so for arm64-v8a and x86_64
#   2. expo prebuild --platform android when android/ is missing or --clean
#   3. Gradle assembleRelease (debug-keystore fallback for local sideload)
#   4. Copy the APK to dist/PeltaComicReader-0.2.0-android.apk
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MOBILE="$ROOT/apps/mobile"
ANDROID_DIR="$MOBILE/android"
DIST="$ROOT/dist"
APK_NAME="PeltaComicReader-0.2.0-android.apk"
CLEAN=0

usage() {
  sed -n '2,10p' "$0"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --clean) CLEAN=1 ;;
    -h|--help) usage; exit 0 ;;
    *)
      echo "build-android-apk.sh: unknown option $1" >&2
      exit 2
      ;;
  esac
  shift
done

export ANDROID_HOME="${ANDROID_HOME:-/home/leonardobetti/Android/Sdk}"
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$ANDROID_HOME}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/home/leonardobetti/Android/Sdk/ndk/27.3.13750724}"

if [[ ! -d "$ANDROID_HOME" ]]; then
  echo "build-android-apk.sh: ANDROID_HOME is missing: $ANDROID_HOME" >&2
  exit 1
fi

if [[ ! -d "$ANDROID_NDK_HOME" ]]; then
  echo "build-android-apk.sh: ANDROID_NDK_HOME is missing: $ANDROID_NDK_HOME" >&2
  exit 1
fi

if ! command -v java >/dev/null 2>&1; then
  echo "build-android-apk.sh: Java 17 is required" >&2
  exit 1
fi

if ! command -v cargo-ndk >/dev/null 2>&1 && ! cargo ndk --version >/dev/null 2>&1; then
  echo "build-android-apk.sh: cargo-ndk is not installed" >&2
  exit 1
fi

if ! command -v npx >/dev/null 2>&1; then
  echo "build-android-apk.sh: npx is required for expo prebuild" >&2
  exit 1
fi

ensure_debug_keystore() {
  local keystore="${HOME}/.android/debug.keystore"
  if [[ -f "$keystore" ]]; then
    printf '%s\n' "$keystore"
    return
  fi
  mkdir -p "${HOME}/.android"
  if ! command -v keytool >/dev/null 2>&1; then
    echo "build-android-apk.sh: keytool is required to create a debug keystore" >&2
    exit 1
  fi
  keytool -genkeypair -v \
    -keystore "$keystore" \
    -storepass android \
    -alias androiddebugkey \
    -keypass android \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US" >/dev/null
  printf '%s\n' "$keystore"
}

latest_build_tool() {
  local tool="$1"
  local match
  match="$(find "$ANDROID_HOME/build-tools" -maxdepth 2 -type f -name "$tool" | sort -V | tail -n 1)"
  if [[ -z "$match" ]]; then
    echo "build-android-apk.sh: Android build-tools $tool not found under $ANDROID_HOME" >&2
    exit 1
  fi
  printf '%s\n' "$match"
}

apk_is_signed() {
  local apk="$1"
  local apksigner
  apksigner="$(latest_build_tool apksigner)"
  "$apksigner" verify "$apk" >/dev/null 2>&1
}

sign_with_debug_keystore() {
  local unsigned="$1"
  local signed="$2"
  local keystore apksigner zipalign aligned
  keystore="$(ensure_debug_keystore)"
  apksigner="$(latest_build_tool apksigner)"
  zipalign="$(latest_build_tool zipalign)"
  aligned="${signed}.aligned"
  "$zipalign" -f -p 4 "$unsigned" "$aligned"
  "$apksigner" sign \
    --ks "$keystore" \
    --ks-pass pass:android \
    --key-pass pass:android \
    --ks-key-alias androiddebugkey \
    --out "$signed" \
    "$aligned"
  rm -f "$aligned"
}

find_release_apk() {
  local dir="$ANDROID_DIR/app/build/outputs/apk/release"
  local candidate
  for candidate in \
    "$dir/app-release.apk" \
    "$dir/app-release-unsigned.apk"
  do
    if [[ -f "$candidate" ]]; then
      printf '%s\n' "$candidate"
      return
    fi
  done
  candidate="$(find "$dir" -maxdepth 1 -type f -name '*.apk' | sort | head -n 1)"
  if [[ -n "$candidate" ]]; then
    printf '%s\n' "$candidate"
    return
  fi
  echo "build-android-apk.sh: no release APK found under $dir" >&2
  exit 1
}

echo "== build Android JNI libraries"
bash "$ROOT/scripts/build-android-core.sh"

if [[ "$CLEAN" -eq 1 && -d "$ANDROID_DIR" ]]; then
  echo "== removing $ANDROID_DIR for a clean prebuild"
  rm -rf "$ANDROID_DIR"
fi

if [[ ! -d "$ANDROID_DIR" ]]; then
  echo "== expo prebuild --platform android"
  (
    cd "$MOBILE"
    CI=1 npx expo prebuild --platform android --non-interactive
  )
fi

if [[ ! -x "$ANDROID_DIR/gradlew" ]]; then
  echo "build-android-apk.sh: missing $ANDROID_DIR/gradlew" >&2
  exit 1
fi

if [[ ! -f "$ANDROID_DIR/local.properties" ]]; then
  printf 'sdk.dir=%s\n' "$ANDROID_HOME" >"$ANDROID_DIR/local.properties"
fi

echo "== gradle assembleRelease"
(
  cd "$ANDROID_DIR"
  ./gradlew assembleRelease --no-daemon
)

built_apk="$(find_release_apk)"
installable_apk="$built_apk"
signed_tmp=""

if ! apk_is_signed "$built_apk"; then
  echo "== signing release APK with the Android debug keystore for local sideload"
  signed_tmp="$(mktemp --suffix=.apk)"
  sign_with_debug_keystore "$built_apk" "$signed_tmp"
  installable_apk="$signed_tmp"
fi

if ! apk_is_signed "$installable_apk"; then
  echo "build-android-apk.sh: APK is not signed and cannot be installed with adb" >&2
  rm -f "$signed_tmp"
  exit 1
fi

mkdir -p "$DIST"
out="$DIST/$APK_NAME"
cp "$installable_apk" "$out"
rm -f "$signed_tmp"
chmod 0644 "$out"

bytes="$(wc -c <"$out" | tr -d ' ')"
echo
echo "=== Android APK ==="
echo "path:  $out"
echo "bytes: $bytes"
ls -lh "$out"
echo
echo "Built $out"
