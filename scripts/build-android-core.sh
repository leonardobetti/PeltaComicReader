#!/usr/bin/env bash
# Cross-compile pelta-mobile-ffi for Android arm64-v8a and x86_64.
#
#   bash scripts/build-android-core.sh
#
# Writes JNI libraries under:
#   apps/mobile/modules/pelta-core-native/android/src/main/jniLibs/
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export ANDROID_HOME="${ANDROID_HOME:-/home/leonardobetti/Android/Sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/home/leonardobetti/Android/Sdk/ndk/27.3.13750724}"

if [[ ! -d "$ANDROID_NDK_HOME" ]]; then
  echo "build-android-core.sh: ANDROID_NDK_HOME is missing: $ANDROID_NDK_HOME" >&2
  exit 1
fi

if ! command -v cargo-ndk >/dev/null 2>&1 && ! cargo ndk --version >/dev/null 2>&1; then
  echo "build-android-core.sh: cargo-ndk is not installed" >&2
  exit 1
fi

COMPAT="$ROOT/scripts/android-unrar-compat.h"
if [[ ! -f "$COMPAT" ]]; then
  echo "build-android-core.sh: missing $COMPAT" >&2
  exit 1
fi

# cargo-ndk defaults to API 21, where bionic does not declare lutimes().
# cc-rs reads both hyphen and underscore target suffixes. Bash cannot export
# hyphenated names, so pass those through env(1).
INCLUDE="-include ${COMPAT}"
export CXXFLAGS_aarch64_linux_android="${CXXFLAGS_aarch64_linux_android:+${CXXFLAGS_aarch64_linux_android} }${INCLUDE}"
export CXXFLAGS_x86_64_linux_android="${CXXFLAGS_x86_64_linux_android:+${CXXFLAGS_x86_64_linux_android} }${INCLUDE}"

# unrar-ng-sys links -lpthread. Android bionic folds pthread into libc and
# ships no libpthread.so, so provide an empty archive for the linker to find.
STUB_DIR="$ROOT/.cache/android-ndk-stubs"
mkdir -p "$STUB_DIR"
if [[ ! -f "$STUB_DIR/libpthread.a" ]]; then
  printf '!<arch>\n' >"$STUB_DIR/libpthread.a"
fi
export RUSTFLAGS="${RUSTFLAGS:+${RUSTFLAGS} }-L ${STUB_DIR}"

OUT="$ROOT/apps/mobile/modules/pelta-core-native/android/src/main/jniLibs"
mkdir -p "$OUT"

env \
  "CXXFLAGS_aarch64-linux-android=${CXXFLAGS_aarch64_linux_android}" \
  "CXXFLAGS_x86_64-linux-android=${CXXFLAGS_x86_64_linux_android}" \
  cargo ndk -t arm64-v8a -t x86_64 -o "$OUT" build --release -p pelta-mobile-ffi

echo
echo "=== Android JNI libraries ==="
for abi in arm64-v8a x86_64; do
  so="$OUT/$abi/libpelta_mobile_ffi.so"
  if [[ ! -f "$so" ]]; then
    echo "build-android-core.sh: missing $so" >&2
    exit 1
  fi
  file "$so"
  ls -lh "$so"
done
