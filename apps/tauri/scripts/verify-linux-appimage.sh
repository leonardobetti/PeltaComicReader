#!/usr/bin/env bash
# Fail the build if the AppImage still ships libwayland (EGL_BAD_PARAMETER on modern Mesa).
set -euo pipefail

shopt -s nullglob
images=(src-tauri/target/release/bundle/appimage/*.AppImage)
if [ ${#images[@]} -eq 0 ]; then
  echo "No AppImage found under src-tauri/target/release/bundle/appimage"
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
