#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# Wraps the dreamroot binary in a minimal macOS .app bundle.
# usage: scripts/macos_bundle.sh path/to/dreamroot path/to/Dreamroot.app
set -eu
bin=$1; app=$2
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../Cargo.toml" | head -n1)
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/Dreamroot"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Dreamroot</string>
  <key>CFBundleDisplayName</key><string>Dreamroot</string>
  <key>CFBundleIdentifier</key><string>io.github.xirtus.dreamroot</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleExecutable</key><string>Dreamroot</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
