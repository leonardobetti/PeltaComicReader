#!/usr/bin/env bash
# Local stand-in for .github/workflows/ci.yml (use when GitHub Actions is
# unavailable). Mirrors the CI jobs, plus a few Linux-only extras.
#
# Usage: bash scripts/ci-local.sh [--flatpak] [--lint] [--tauri-check]
#   --flatpak      also build the linux-gnome Flatpak locally (slow)
#   --lint         also run Biome lint (not part of ci.yml today)
#   --tauri-check  also run `cargo check` on apps/tauri/src-tauri (Linux; needs webkit2gtk-4.1)
# Env: PELTA_FLATPAK_ARGS  extra flatpak-builder args for --flatpak (e.g. "--install")
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DO_FLATPAK=0 DO_LINT=0 DO_TAURI=0
for arg in "$@"; do
  case "$arg" in
    --flatpak) DO_FLATPAK=1 ;;
    --lint) DO_LINT=1 ;;
    --tauri-check) DO_TAURI=1 ;;
    -h|--help) sed -n '2,11p' "$0"; exit 0 ;;
    *) echo "ci-local: unknown option $arg" >&2; exit 2 ;;
  esac
done

NAMES=() RESULTS=() FAILED=0
record() { NAMES+=("$1"); RESULTS+=("$2"); }

step() { # step <name> <command...>
  local name="$1"; shift
  echo
  echo "=== $name"
  local start=$SECONDS
  if "$@"; then
    record "$name" "PASS ($((SECONDS - start))s)"
  else
    record "$name" "FAIL ($((SECONDS - start))s)"
    FAILED=1
  fi
}

skip() { # skip <name> <reason>
  echo
  echo "=== $1: SKIPPED ($2)"
  record "$1" "SKIP ($2)"
}

# --- ci.yml job: web-assets -------------------------------------------------
step "web-assets: bun install --frozen-lockfile" bun install --frozen-lockfile
step "web-assets: build web reader (bun run build:web)" bun run build:web
step "web-assets: build landing site (bun run build:site, incl. astro check)" bun run build:site

# --- ci.yml job: desktop (Tauri) ---------------------------------------------
skip "desktop: Tauri build" "macOS/Windows only in CI"

# --- Linux extras --------------------------------------------------------------
if [[ -f apps/linux-gnome/packaging/com.pelta.ComicReader.yml ]]; then
  step "linux-gnome: Flatpak finish-args have no X11" bash scripts/check-flatpak-no-x11.sh
fi

if command -v cargo >/dev/null 2>&1; then
  step "linux-gnome: cargo check" cargo check --manifest-path apps/linux-gnome/Cargo.toml
else
  skip "linux-gnome: cargo check" "cargo not found"
fi

if [[ $DO_TAURI == 1 ]]; then
  step "tauri: cargo check (Linux, optional)" cargo check --manifest-path apps/tauri/src-tauri/Cargo.toml
else
  skip "tauri: cargo check (Linux, optional)" "pass --tauri-check"
fi

if [[ $DO_LINT == 1 ]]; then
  step "biome lint (optional; not in ci.yml)" bun run lint
else
  skip "biome lint (optional; not in ci.yml)" "pass --lint"
fi

flatpak_build() {
  local builder
  if command -v flatpak-builder >/dev/null 2>&1; then
    builder=(flatpak-builder)
  elif flatpak info org.flatpak.Builder >/dev/null 2>&1; then
    builder=(flatpak run --filesystem="$ROOT")
  else
    echo "Neither flatpak-builder nor org.flatpak.Builder is installed." >&2
    return 1
  fi
  local work
  work="$(mktemp -d "${TMPDIR:-/tmp}/pelta-flatpak-XXXXXX")"
  if [[ ${builder[0]} == flatpak ]]; then
    builder+=(--filesystem="$work" org.flatpak.Builder)
  fi
  bun run sync:linux-gnome
  # Extra flatpak-builder args, e.g. PELTA_FLATPAK_ARGS="--install" to install it (--user).
  local extra=()
  read -r -a extra <<< "${PELTA_FLATPAK_ARGS:-}"
  local rc=0
  "${builder[@]}" --user --install-deps-from=flathub --force-clean "${extra[@]}" \
    --state-dir="$work/state" "$work/build-dir" \
    "$ROOT/apps/linux-gnome/packaging/com.pelta.ComicReader.yml" || rc=$?
  rm -rf "$work"
  return $rc
}

if [[ $DO_FLATPAK == 1 ]]; then
  step "linux-gnome: Flatpak build (optional)" flatpak_build
else
  skip "linux-gnome: Flatpak build (optional)" "pass --flatpak"
fi

# --- summary -----------------------------------------------------------------
echo
echo "=== ci-local summary ($(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo '?') @ $(git rev-parse --short HEAD 2>/dev/null || echo '?'))"
for i in "${!NAMES[@]}"; do
  printf '%-72s %s\n' "${NAMES[$i]}" "${RESULTS[$i]}"
done
if [[ $FAILED == 1 ]]; then
  echo "RESULT: FAIL"
  exit 1
fi
echo "RESULT: PASS"
