#!/usr/bin/env bash
# Build a Linux x86_64 Wayland-only AppImage for Pelta Comic Reader.
#
#   bash scripts/build-appimage.sh              # cargo build --release, then pack
#   bash scripts/build-appimage.sh --skip-build # pack target/release/pelta-desktop
#
# Host-lib policy: bundle only the pelta-desktop binary, the .desktop file,
# AppRun, and icons. Never bundle host glibc, libwayland*, libX11*, the Vulkan
# loader, Mesa/GPU ICDs, or fontconfig. Those stay on the target machine so the
# AppImage can use the compositor and GPU already installed there.
#
# Runtime requirements on the host:
#   - a Wayland compositor
#   - Vulkan loader plus a working GPU ICD
#   - fontconfig
#   - libxkbcommon
#   - xdg-desktop-portal (native file pickers)
# If FUSE is unavailable, run with APPIMAGE_EXTRACT_AND_RUN=1.
#
# The AppImage needs the build host glibc or newer. GitHub Actions builds on
# ubuntu-22.04 for a portable glibc baseline.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PACKAGING="$ROOT/packaging/linux"
DIST="$ROOT/dist"
CACHE="$ROOT/.cache/appimage"
ARCH="${ARCH:-x86_64}"
SKIP_BUILD=0

APPIMAGETOOL_VERSION=1.9.1
APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
APPIMAGETOOL_URL="https://github.com/AppImage/appimagetool/releases/download/${APPIMAGETOOL_VERSION}/appimagetool-x86_64.AppImage"

usage() {
  sed -n '2,8p' "$0"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip-build) SKIP_BUILD=1 ;;
    -h|--help) usage; exit 0 ;;
    *)
      echo "build-appimage.sh: unknown option $1" >&2
      exit 2
      ;;
  esac
  shift
done

if [[ "$(uname -s)" != Linux ]]; then
  echo "build-appimage.sh runs on Linux" >&2
  exit 1
fi

if [[ "$(uname -m)" != x86_64 ]]; then
  echo "build-appimage.sh currently supports x86_64 (got $(uname -m))" >&2
  exit 1
fi

if [[ "$ARCH" != x86_64 ]]; then
  echo "build-appimage.sh currently supports ARCH=x86_64 (got $ARCH)" >&2
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  PATH="${HOME}/.cargo/bin:${PATH}"
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust is not installed: https://rustup.rs" >&2
  exit 1
fi

crate_version="$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$ROOT/crates/pelta-desktop/Cargo.toml" | head -n 1)"
if [[ -z "$crate_version" ]]; then
  echo "build-appimage.sh: could not read pelta-desktop version" >&2
  exit 1
fi
# Milestone 1 artifact name drops the crate prerelease suffix (0.2.0-alpha.1 -> 0.2.0).
version="${crate_version%%-*}"

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  echo "== cargo build --release -p pelta-desktop"
  (
    cd "$ROOT"
    cargo build --release -p pelta-desktop
  )
fi

binary="$ROOT/target/release/pelta-desktop"
if [[ ! -x "$binary" ]]; then
  echo "build-appimage.sh: binary not found at $binary" >&2
  exit 1
fi

echo "== ldd $binary"
ldd_out="$(ldd "$binary")"
printf '%s\n' "$ldd_out"
if printf '%s\n' "$ldd_out" | grep -Eq 'libarchive|libX11|libxcb'; then
  echo "build-appimage.sh: pelta-desktop must not link libarchive, libX11, or libxcb" >&2
  exit 1
fi

for required in \
  "$PACKAGING/AppRun" \
  "$PACKAGING/com.pelta.ComicReader.desktop" \
  "$PACKAGING/com.pelta.ComicReader.svg" \
  "$PACKAGING/com.pelta.ComicReader.png"
do
  if [[ ! -e "$required" ]]; then
    echo "build-appimage.sh: missing $required" >&2
    exit 1
  fi
done

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
appdir="$work/PeltaComicReader.AppDir"

mkdir -p \
  "$appdir/usr/bin" \
  "$appdir/usr/share/applications" \
  "$appdir/usr/share/icons/hicolor/256x256/apps" \
  "$appdir/usr/share/icons/hicolor/scalable/apps"

install -m 0755 "$binary" "$appdir/usr/bin/pelta-desktop"
install -m 0755 "$PACKAGING/AppRun" "$appdir/AppRun"
install -m 0644 "$PACKAGING/com.pelta.ComicReader.desktop" "$appdir/com.pelta.ComicReader.desktop"
install -m 0644 "$PACKAGING/com.pelta.ComicReader.desktop" "$appdir/usr/share/applications/com.pelta.ComicReader.desktop"
install -m 0644 "$PACKAGING/com.pelta.ComicReader.svg" "$appdir/com.pelta.ComicReader.svg"
install -m 0644 "$PACKAGING/com.pelta.ComicReader.svg" "$appdir/usr/share/icons/hicolor/scalable/apps/com.pelta.ComicReader.svg"
install -m 0644 "$PACKAGING/com.pelta.ComicReader.png" "$appdir/com.pelta.ComicReader.png"
install -m 0644 "$PACKAGING/com.pelta.ComicReader.png" "$appdir/usr/share/icons/hicolor/256x256/apps/com.pelta.ComicReader.png"

if find "$appdir" \( -name '*.so' -o -name '*.so.*' \) | grep -q .; then
  echo "build-appimage.sh: AppDir must not bundle shared libraries" >&2
  find "$appdir" \( -name '*.so' -o -name '*.so.*' \) >&2
  exit 1
fi

resolve_appimagetool() {
  if [[ -n "${APPIMAGETOOL:-}" ]]; then
    printf '%s\n' "$APPIMAGETOOL"
    return
  fi
  if command -v appimagetool >/dev/null 2>&1; then
    command -v appimagetool
    return
  fi

  mkdir -p "$CACHE"
  local cached="$CACHE/appimagetool-${APPIMAGETOOL_VERSION}-x86_64.AppImage"
  if [[ ! -x "$cached" ]]; then
    echo "== downloading appimagetool ${APPIMAGETOOL_VERSION} (x86_64)" >&2
    if ! command -v curl >/dev/null 2>&1; then
      echo "build-appimage.sh: curl is required to download appimagetool" >&2
      exit 1
    fi
    curl -fsSL "$APPIMAGETOOL_URL" -o "$cached.tmp"
    printf '%s  %s\n' "$APPIMAGETOOL_SHA256" "$cached.tmp" | sha256sum -c - >/dev/null
    chmod 0755 "$cached.tmp"
    mv "$cached.tmp" "$cached"
  fi
  printf '%s\n' "$cached"
}

appimagetool="$(resolve_appimagetool)"
mkdir -p "$DIST"
image="$DIST/PeltaComicReader-${version}-x86_64.AppImage"
rm -f "$image"

echo "== packing $image"
ARCH="$ARCH" APPIMAGE_EXTRACT_AND_RUN=1 "$appimagetool" --no-appstream "$appdir" "$image"
chmod 0755 "$image"

echo
echo "== sizes"
echo "binary:   $(du -h "$binary" | cut -f1)  ($binary)"
echo "AppImage: $(du -h "$image" | cut -f1)  ($image)"
echo
echo "== ldd summary"
printf '%s\n' "$ldd_out"
echo
echo "Built $image"
