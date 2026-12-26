#!/usr/bin/env bash
# Verify a macOS DMG the way Gatekeeper will see it after a browser download.
# Runs on macOS only (hdiutil, codesign, spctl, stapler, lipo).
#
# Usage: scripts/verify-macos-dmg.sh <file.dmg> <arm64|x86_64> <adhoc|notarized>
#   adhoc      bundle must carry a valid, sealed ad-hoc signature. Gatekeeper still
#              rejects it (not notarized); the verdict is printed, not enforced.
#   notarized  bundle must be Developer ID signed, notarized, and stapled.
set -euo pipefail

DMG="$1" ARCH="$2" EXPECT="$3"
case "$ARCH" in arm64|x86_64) ;; *) echo "bad arch: $ARCH" >&2; exit 2 ;; esac
case "$EXPECT" in adhoc|notarized) ;; *) echo "bad expectation: $EXPECT" >&2; exit 2 ;; esac

FAILED=0
check() { # check <description> <command...>
  local description="$1"; shift
  if "$@"; then echo "PASS  $description"; else echo "FAIL  $description"; FAILED=1; fi
}
indent() { sed 's/^/      /'; }

echo "sha256  $(shasum -a 256 "$DMG" | cut -d' ' -f1)  $(basename "$DMG")"
check "hdiutil verify" hdiutil verify -quiet "$DMG"

MOUNT="$(mktemp -d)"
WORK="$(mktemp -d)"
trap 'hdiutil detach -quiet "$MOUNT" 2>/dev/null || true; rm -rf "$WORK"' EXIT
hdiutil attach -nobrowse -readonly -quiet -mountpoint "$MOUNT" "$DMG"

APP="$(find "$MOUNT" -maxdepth 1 -name '*.app' -print -quit)"
[[ -n "$APP" ]] || { echo "FAIL  no .app at the root of the DMG"; exit 1; }
check "Applications symlink" test -L "$MOUNT/Applications"

EXE="$APP/Contents/MacOS/$(defaults read "$APP/Contents/Info.plist" CFBundleExecutable)"
check "main executable is executable" test -x "$EXE"
ARCHS="$(lipo -archs "$EXE")"
check "architectures: $ARCHS (want $ARCH)" grep -qw "$ARCH" <<<"$ARCHS"

if [[ $ARCH == "$(uname -m)" ]]; then
  "$EXE" >/dev/null 2>&1 &
  PID=$!
  sleep 10
  check "app still running 10s after launch" kill -0 "$PID"
  kill "$PID" 2>/dev/null || true
fi

codesign -dv --verbose=4 "$APP" 2>&1 | indent || true
check "bundle seal (_CodeSignature/CodeResources)" test -f "$APP/Contents/_CodeSignature/CodeResources"
check "codesign --verify --deep --strict" codesign --verify --deep --strict --verbose=2 "$APP"

# Judge a quarantined copy, which is what a browser download hands to Gatekeeper.
QAPP="$WORK/$(basename "$APP")"
ditto "$APP" "$QAPP"
xattr -w com.apple.quarantine "0083;$(printf '%x' "$(date +%s)");Safari;" "$QAPP"
SPCTL="$(spctl --assess --type execute -vv "$QAPP" 2>&1 || true)"
indent <<<"$SPCTL"

SIGNATURE="$(codesign -dv "$APP" 2>&1 || true)"
if [[ $EXPECT == adhoc ]]; then
  check "ad-hoc signature" grep -qx "Signature=adhoc" <<<"$SIGNATURE"
else
  check "Developer ID team" grep -qx "TeamIdentifier=[A-Z0-9]\{10\}" <<<"$SIGNATURE"
  check "spctl accepts as Notarized Developer ID" grep -qx "source=Notarized Developer ID" <<<"$SPCTL"
  check "stapler validate" xcrun stapler validate "$APP"
fi

exit "$FAILED"
