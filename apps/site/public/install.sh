#!/usr/bin/env bash
# Pelta CBR installer for Linux (Flatpak) and macOS.
#
#   curl -fsSL https://peltacbr.vercel.app/install.sh | bash
#   curl -fsSL https://peltacbr.vercel.app/install.sh | bash -s -- --yes
#
# Downloads the current build for this machine's processor. On Linux it checks
# Flatpak and Flathub first; on macOS it copies the app into Applications.
# Must stay compatible with macOS's bash 3.2.
set -euo pipefail

SITE_URL="${PELTA_SITE_URL:-https://peltacbr.vercel.app}"
RELEASES_URL="https://github.com/leonardobetti/pelta-cbr-linux/releases"
APP_ID="com.pelta.ComicReader"
APP_NAME="Pelta CBR"
FLATHUB_URL="https://dl.flathub.org/repo/flathub.flatpakrepo"
BRAND="#FF5216"

GUM_VERSION="2.0.2"
# From https://github.com/charmbracelet/gum/releases/download/v2.0.2/checksums.txt
gum_sha256() {
  case "$1" in
    Linux_x86_64) echo d842e06d93dbed90af48cb8dd10698db6f22e331fc40346bb37bbc753109edc2 ;;
    Linux_arm64) echo 8ebf8b54ec1e8c81f2bb58b59ff9b70998186a4d11375f0cf357b80e0ccfa1d5 ;;
    Darwin_x86_64) echo 5374966c7c7199ea879fcaa525ddc6d447a098d3d35496e430a9a1ef38d30485 ;;
    Darwin_arm64) echo 4777a69b1170b8db23c95d5889fb32186cfda1a3ac950d339aa17e3513633890 ;;
  esac
}

ASSUME_YES=0
INTERACTIVE=0
GUM=""
WORK=""
MOUNT=""
VERSION=""
HELP_URL="$SITE_URL"

cleanup() {
  if [[ -n $MOUNT ]]; then hdiutil detach -quiet "$MOUNT" 2>/dev/null || true; fi
  if [[ -n $WORK ]]; then rm -rf "$WORK"; fi
}
trap cleanup EXIT

usage() {
  cat <<EOF
Install $APP_NAME on Linux (Flatpak) or macOS.

Usage: curl -fsSL $SITE_URL/install.sh | bash [-s -- OPTIONS]

Options:
  -y, --yes   Answer yes to every prompt (needed without a terminal)
  -h, --help  Show this help
EOF
}

# --- output -------------------------------------------------------------------

line() { # line <color> <symbol> <message>
  if [[ -n $GUM ]]; then
    printf '%s %s\n' "$("$GUM" style --foreground "$1" --bold "$2")" "$3"
  else
    printf '%s %s\n' "$2" "$3"
  fi
}
step() { line "$BRAND" "›" "$*"; }
ok() { line 2 "✓" "$*"; }
warn() { line 3 "!" "$*" >&2; }
die() {
  line 1 "✗" "$*" >&2
  exit 1
}

header() {
  if [[ -n $GUM ]]; then
    "$GUM" style --border rounded --border-foreground "$BRAND" --padding "0 2" --margin "1 0" \
      --bold "$APP_NAME installer"
  else
    printf '\n%s installer\n\n' "$APP_NAME"
  fi
}

# confirm <question>: yes with --yes, fails without a terminal.
confirm() {
  if [[ $ASSUME_YES == 1 ]]; then return 0; fi
  if [[ $INTERACTIVE == 0 ]]; then
    die "$1 needs an answer. Rerun with: curl -fsSL $SITE_URL/install.sh | bash -s -- --yes"
  fi
  if [[ -n $GUM ]]; then
    "$GUM" confirm --selected.background "$BRAND" "$1" </dev/tty
  else
    local reply
    read -r -p "$1 [y/N] " reply </dev/tty
    [[ $reply == [yY]* ]]
  fi
}

# offer <question>: only asks in an interactive session, never assumes yes.
offer() {
  [[ $INTERACTIVE == 1 && $ASSUME_YES == 0 ]] || return 1
  confirm "$1"
}

spin() { # spin <title> <command...>
  local title="$1"
  shift
  if [[ -n $GUM ]]; then
    "$GUM" spin --spinner dot --spinner.foreground "$BRAND" --show-error --title "$title" -- "$@"
  else
    printf '%s\n' "$title"
    "$@"
  fi
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# Use the system gum when it is recent enough, otherwise fetch a verified copy
# into the temp dir. Without either, or without a terminal, fall back to plain text.
ensure_gum() {
  [[ $INTERACTIVE == 1 ]] || return 0
  local found
  if found="$(command -v gum 2>/dev/null)"; then
    local v
    v="$("$found" --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+' | head -n1 || true)"
    if [[ -n $v && (${v%%.*} -ge 1 || ${v#*.} -ge 14) ]]; then
      GUM="$found"
      return
    fi
  fi

  local os arch target
  case "$(uname -s)" in
    Linux) os=Linux ;;
    Darwin) os=Darwin ;;
    *) return 0 ;;
  esac
  case "$(uname -m)" in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=arm64 ;;
    *) return 0 ;;
  esac
  target="${os}_${arch}"

  local tarball="$WORK/gum.tar.gz"
  curl -fsSL -o "$tarball" \
    "https://github.com/charmbracelet/gum/releases/download/v${GUM_VERSION}/gum_${GUM_VERSION}_${target}.tar.gz" ||
    return 0
  if [[ "$(sha256_of "$tarball")" != "$(gum_sha256 "$target")" ]]; then
    warn "gum download failed its checksum, continuing without it"
    return 0
  fi
  tar -xzf "$tarball" -C "$WORK" --strip-components=1 "gum_${GUM_VERSION}_${target}/gum" || return 0
  GUM="$WORK/gum"
}

# --- downloads ----------------------------------------------------------------

# fetch <download name> <dest> <label>
# The site redirects version-less names to the current build: a GitHub release
# asset (.../releases/download/v1.2.3/...) or a file it hosts (/download/v1.2.3/...).
fetch() {
  local status asset
  status="$(curl -sS -o /dev/null -w '%{http_code} %{redirect_url}' "$SITE_URL/download/$1")" ||
    die "Could not reach $SITE_URL. Check your connection and try again."
  asset="${status#* }"
  case "${status%% *}" in
    30[1278]) ;;
    404) die "No $3 is published yet. Check $HELP_URL" ;;
    *) die "$SITE_URL answered HTTP ${status%% *}. Try again later, or use $HELP_URL" ;;
  esac
  if [[ $asset =~ /download/(v[0-9][^/]*)/ ]]; then VERSION="${BASH_REMATCH[1]}"; fi

  spin "Downloading $APP_NAME ${VERSION:+$VERSION }($3)…" curl -fsSL --retry 2 -o "$2" "$asset" ||
    die "Download failed. Try again, or get it from $HELP_URL"
  ok "Downloaded $APP_NAME ${VERSION:+$VERSION }($3)"
}

# --- Linux --------------------------------------------------------------------

flatpak_install_command() {
  [[ -r /etc/os-release ]] || return 0
  local ids
  # shellcheck source=/dev/null
  ids="$(. /etc/os-release && echo "${ID:-} ${ID_LIKE:-}")"
  local id
  for id in $ids; do
    case "$id" in
      fedora | rhel | centos) echo "sudo dnf install -y flatpak" && return ;;
      debian | ubuntu) echo "sudo apt-get update && sudo apt-get install -y flatpak" && return ;;
      arch) echo "sudo pacman -S --needed --noconfirm flatpak" && return ;;
      opensuse* | suse) echo "sudo zypper --non-interactive install flatpak" && return ;;
      alpine) echo "sudo apk add flatpak" && return ;;
      void) echo "sudo xbps-install -Sy flatpak" && return ;;
    esac
  done
}

FLATPAK_WAS_MISSING=0

ensure_flatpak() {
  if command -v flatpak >/dev/null 2>&1; then
    ok "Flatpak $(flatpak --version | awk '{print $2}') is installed"
    return
  fi
  FLATPAK_WAS_MISSING=1
  warn "Flatpak is not installed."
  local cmd
  cmd="$(flatpak_install_command)"
  [[ -n $cmd ]] || die "Install Flatpak for your distro (https://flathub.org/setup), then run this again."
  confirm "Install Flatpak now? ($cmd)" || die "$APP_NAME needs Flatpak. See https://flathub.org/setup"
  sh -c "$cmd" </dev/null || die "Installing Flatpak failed. See https://flathub.org/setup"
  ok "Flatpak installed"
}

# The bundle's GNOME runtime comes from Flathub, so the install scope needs it.
ensure_flathub() {
  local scope="$1"
  if flatpak remotes "$scope" --columns=name,url 2>/dev/null | grep -qE '^flathub[[:space:]]|flathub\.org/repo'; then
    ok "Flathub is set up"
    return
  fi
  spin "Adding the Flathub remote…" flatpak remote-add "$scope" --if-not-exists flathub "$FLATHUB_URL" ||
    die "Could not add Flathub. See https://flathub.org/setup"
  ok "Flathub added"
}

install_linux() {
  case "$(uname -m)" in
    x86_64 | amd64 | aarch64 | arm64) ;;
    *) die "$APP_NAME ships for x86_64 and ARM64 (aarch64) Linux. This machine is $(uname -m)." ;;
  esac

  HELP_URL="$RELEASES_URL"
  ensure_flatpak

  local arch
  arch="$(flatpak --default-arch)"
  case "$arch" in
    x86_64 | aarch64) ok "Processor: $arch" ;;
    *) die "$APP_NAME ships for x86_64 and ARM64 (aarch64). Flatpak reports $arch." ;;
  esac

  # Keep an existing system-wide install where it is; otherwise install for this user (no sudo).
  local scope=--user
  if flatpak info --system "$APP_ID" >/dev/null 2>&1; then scope=--system; fi

  ensure_flathub "$scope"

  local bundle="$WORK/pelta-linux-$arch.flatpak"
  fetch "pelta-linux-$arch.flatpak" "$bundle" "$arch Flatpak"

  step "Installing. The first install also fetches the GNOME runtime and can take a few minutes."
  flatpak install "$scope" -y --reinstall --bundle "$bundle" </dev/null ||
    die "flatpak install failed. The output above has the details."

  ok "$APP_NAME ${VERSION:+$VERSION }is installed"
  if [[ $FLATPAK_WAS_MISSING == 1 ]]; then
    warn "Flatpak was just installed: log out and back in so $APP_NAME shows up in your app menu."
  fi
  if offer "Open $APP_NAME now?"; then
    (flatpak run "$APP_ID" >/dev/null 2>&1 &)
  fi
  step "Open it from your app menu, or run: flatpak run $APP_ID"
}

# --- macOS --------------------------------------------------------------------

install_macos() {
  local arch label
  case "$(uname -m)" in
    arm64) arch=arm64 ;;
    x86_64)
      # A Rosetta shell reports x86_64 on Apple silicon.
      if [[ "$(sysctl -n sysctl.proc_translated 2>/dev/null || true)" == 1 ]]; then arch=arm64; else arch=x64; fi
      ;;
    *) die "Unsupported Mac processor: $(uname -m)" ;;
  esac
  if [[ $arch == arm64 ]]; then label="Apple silicon"; else label="Intel"; fi
  ok "Processor: $label"

  local dmg="$WORK/pelta-macos-$arch.dmg"
  fetch "pelta-macos-$arch.dmg" "$dmg" "$label disk image"

  MOUNT="$WORK/mnt"
  mkdir -p "$MOUNT"
  spin "Opening the disk image…" hdiutil attach -nobrowse -readonly -quiet -mountpoint "$MOUNT" "$dmg" ||
    die "Could not open the disk image."

  local app
  app="$(find "$MOUNT" -maxdepth 1 -name '*.app' -print | head -n1)"
  [[ -n $app ]] || die "The disk image does not contain an app."

  local dest_dir=/Applications
  if [[ ! -w $dest_dir ]]; then
    dest_dir="$HOME/Applications"
    mkdir -p "$dest_dir"
  fi
  local dest
  dest="$dest_dir/$(basename "$app")"
  if [[ -e $dest ]]; then
    step "Replacing the existing $(basename "$app")"
    rm -rf "$dest"
  fi
  spin "Copying to $dest_dir…" ditto "$app" "$dest" || die "Could not copy the app to $dest_dir."
  hdiutil detach -quiet "$MOUNT" || true
  MOUNT=""

  ok "$APP_NAME ${VERSION:+$VERSION }is installed in $dest_dir"
  if offer "Open $APP_NAME now?"; then open "$dest"; fi
}

# --- main ---------------------------------------------------------------------

main() {
  while [[ $# -gt 0 ]]; do
    case "$1" in
      -y | --yes) ASSUME_YES=1 ;;
      -h | --help)
        usage
        return 0
        ;;
      *)
        usage >&2
        return 2
        ;;
    esac
    shift
  done

  if [[ -t 1 ]] && { : </dev/tty; } 2>/dev/null; then INTERACTIVE=1; fi
  command -v curl >/dev/null 2>&1 || die "curl is required."
  WORK="$(mktemp -d "${TMPDIR:-/tmp}/pelta-install.XXXXXX")"

  ensure_gum
  header

  case "$(uname -s)" in
    Linux) install_linux ;;
    Darwin) install_macos ;;
    *) die "This installer supports Linux and macOS. For Windows, download the installer from $SITE_URL" ;;
  esac
}

main "$@"
