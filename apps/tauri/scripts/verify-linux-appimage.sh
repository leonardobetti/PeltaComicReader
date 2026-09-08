#!/usr/bin/env bash
# Fail the build if the AppImage still ships libwayland (EGL_BAD_PARAMETER on modern Mesa).
set -euo pipefail

# Resolve AppImage path relative to this script's location (monorepo-aware)
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APPIMAGE_DIR="$SCRIPT_DIR/../src-tauri/target/release/bundle/appimage"

shopt -s nullglob
images=("$APPIMAGE_DIR"/*.AppImage)
if [ ${#images[@]} -eq 0 ]; then
  echo "No AppImage found under $APPIMAGE_DIR"
  exit 1
fi

appimage="${images[0]}"
chmod +x "$appimage"

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
cp "$appimage" "$workdir/app.AppImage"

(
  cd "$workdir"
  ./app.AppImage --appimage-extract >/dev/null
  leftover="$(find squashfs-root -name 'libwayland-*.so*' || true)"
  if [ -n "$leftover" ]; then
    echo "AppImage still bundles libwayland (causes EGL_BAD_PARAMETER):"
    echo "$leftover"
    exit 1
  fi
)

echo "OK: no bundled libwayland in $appimage"
