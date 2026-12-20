#!/usr/bin/env bash
# Build a .deb and a .tar.gz for Linux. Run from the repo root.
set -euo pipefail
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
ARCH=$(dpkg --print-architecture 2>/dev/null || echo amd64)
cargo build --release
OUT=dist; PKG=$OUT/deb/claude-switcher_${VER}_${ARCH}
rm -rf "$PKG"; mkdir -p "$PKG/DEBIAN" "$PKG/usr/bin" "$PKG/usr/share/applications" \
  "$PKG/usr/share/icons/hicolor/256x256/apps"
install -m755 target/release/claude-switcher "$PKG/usr/bin/"
install -m644 packaging/linux/claude-switcher.desktop "$PKG/usr/share/applications/"
install -m644 assets/icon_256.png "$PKG/usr/share/icons/hicolor/256x256/apps/claude-switcher.png"
cat > "$PKG/DEBIAN/control" <<CTRL
Package: claude-switcher
Version: $VER
Section: utils
Priority: optional
Architecture: $ARCH
Depends: libc6, libgl1, libegl1, libxkbcommon0
Maintainer: Claude Account Switcher contributors <noreply@users.noreply.github.com>
Description: Switch Claude Desktop accounts from the system tray
 Keeps each Claude Desktop sign-in as a separate profile and swaps
 between them in one click.
CTRL
dpkg-deb --build --root-owner-group "$PKG" "$OUT/ClaudeAccountSwitcher-${VER}-linux-${ARCH}.deb"
tar -C target/release -czf "$OUT/ClaudeAccountSwitcher-${VER}-linux-${ARCH}.tar.gz" claude-switcher
rm -rf "$OUT/deb"
ls -la "$OUT"
