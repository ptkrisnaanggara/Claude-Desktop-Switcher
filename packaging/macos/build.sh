#!/usr/bin/env bash
# Build a universal (Apple Silicon + Intel) .app and .dmg. Run on a Mac from the repo root.
# Requires: Rust (rustup) and Xcode Command Line Tools.
set -euo pipefail
VER=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
APP="dist/Claude Account Switcher.app"
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/claude-switcher" \
  target/aarch64-apple-darwin/release/claude-switcher \
  target/x86_64-apple-darwin/release/claude-switcher

# .icns icon
ICONSET=$(mktemp -d)/icon.iconset; mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s assets/icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) assets/icon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Claude Account Switcher</string>
  <key>CFBundleDisplayName</key><string>Claude Account Switcher</string>
  <key>CFBundleIdentifier</key><string>io.github.claude-account-switcher</string>
  <key>CFBundleVersion</key><string>$VER</string>
  <key>CFBundleShortVersionString</key><string>$VER</string>
  <key>CFBundleExecutable</key><string>claude-switcher</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSUIElement</key><true/>
  <key>NSAppleEventsUsageDescription</key><string>Used to quit Claude Desktop before switching accounts.</string>
</dict></plist>
PLIST

codesign --force --deep -s - "$APP"   # ad-hoc signature
DMG="dist/ClaudeAccountSwitcher-${VER}-macos.dmg"; rm -f "$DMG"
STAGE=$(mktemp -d); cp -R "$APP" "$STAGE/"; ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "Claude Account Switcher" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
ls -la dist
