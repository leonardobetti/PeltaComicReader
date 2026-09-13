# Pelta Comic Reader — Linux GNOME Edition

**Status:** Planning / Early Development

This directory contains the Linux-specific distribution of Pelta Comic Reader using the official GNOME stack:
- **Toolkit:** GTK 4 + WebKitGTK 6.0
- **Runtime:** org.gnome.Platform (Wayland-native)
- **Distribution:** Flatpak (primary), optional .deb/.rpm (future)

## Why a separate Linux app?

AppImage builds using Tauri have repeatedly failed with Wayland/WebKit crashes. This implementation uses modern GNOME technologies that are fully Wayland-compatible and officially supported.

**Other platforms remain unchanged:**
- macOS/Windows → Continue using `apps/tauri` (Tauri)
- Android → Continue using `apps/capacitor` (Capacitor)

## Documentation

**📖 Full implementation plan:** See [`PLAN.md`](./PLAN.md)

The plan document contains:
- Architecture design
- Phased implementation guide (6 phases, Cursor-ready)
- CI/CD pipeline design
- Security & testing checklists
- Distro dependency matrix
- Bridge protocol specification

## Quick Start (Development)

**Prerequisites:**
- Rust toolchain (1.70+)
- GTK 4 development libraries
- WebKitGTK 6.0 development libraries

**Ubuntu 24.04+:**
```bash
sudo apt-get install libgtk-4-dev libwebkitgtk-6.0-dev
```

**Fedora 39+:**
```bash
sudo dnf install gtk4-devel webkitgtk6.0-devel
```

**Build and run:**
```bash
cd apps/linux-gnome
cargo build
cargo run
```

## Building Flatpak

See `packaging/` directory and `PLAN.md` Phase 4 for detailed instructions.

**Quick test:**
```bash
cd packaging
flatpak-builder --user --install --force-clean \
  build-dir com.pelta.ComicReader.yml
flatpak run com.pelta.ComicReader
```

## Current Status

- [x] Planning document complete
- [ ] Phase 1: GTK4 + WebKit6 skeleton
- [ ] Phase 2: Embed web app
- [ ] Phase 3: Bridge + features
- [ ] Phase 4: Flatpak packaging
- [ ] Phase 5: CI pipeline
- [ ] Phase 6: Optional native packages

## Contributing

This is part of the main Pelta Comic Reader project. For general contribution guidelines, see the root README.

For Linux-specific work, start by reading `PLAN.md` in this directory.
