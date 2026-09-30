#!/usr/bin/env bash
# Local packaging / quality pipeline for the web reader, landing site and Tauri.
# GitHub Actions builds the landing site (ci.yml) and the Tauri desktop apps (desktop.yml).
# The Linux app lives in its own repo: https://github.com/leonardobetti/pelta-cbr-linux
#
# Usage: bash scripts/ci-local.sh [--lint] [--tauri-check]
#   --lint         also run Biome lint
#   --tauri-check  also run `cargo check` on apps/tauri/src-tauri (Linux; needs webkit2gtk-4.1)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DO_LINT=0 DO_TAURI=0
for arg in "$@"; do
  case "$arg" in
    --lint) DO_LINT=1 ;;
    --tauri-check) DO_TAURI=1 ;;
    -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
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

# --- installs + web/site ------------------------------------------------------
step "bun install --frozen-lockfile" bun install --frozen-lockfile
step "build web reader (bun run build:web)" bun run build:web
step "build landing site (bun run build:site)" bun run build:site

if command -v shellcheck >/dev/null 2>&1; then
  step "shellcheck install.sh" shellcheck -s bash apps/site/public/install.sh
else
  skip "shellcheck install.sh" "shellcheck not found"
fi

# --- Tauri desktop (packaged on GitHub Actions: desktop.yml) ----------------
skip "desktop: Tauri build" "built and verified by desktop.yml (or pass --tauri-check)"

if [[ $DO_TAURI == 1 ]]; then
  step "tauri: cargo check (Linux, optional)" cargo check --manifest-path apps/tauri/src-tauri/Cargo.toml
else
  skip "tauri: cargo check (Linux, optional)" "pass --tauri-check"
fi

if [[ $DO_LINT == 1 ]]; then
  step "biome lint (optional)" bun run lint
else
  skip "biome lint (optional)" "pass --lint"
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
