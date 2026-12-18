#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source scripts/build/host.sh
resources="${1:?Xcode resources path required}"
export CARGO_TARGET_DIR="$PWD/build/rust"
export MACOSX_DEPLOYMENT_TARGET=14.0
mkdir -p "$resources"
cargo build --manifest-path rust/Cargo.toml --locked --release --target aarch64-apple-darwin -p bridge -p cli
lib="$CARGO_TARGET_DIR/aarch64-apple-darwin/release"
xcrun --sdk macosx swiftc -target arm64-apple-macosx14.0 -swift-version 5 -O -parse-as-library \
  -import-objc-header macOS/Bridge.h macOS/NativeLauncher/Launcher.swift -L "$lib" -lbridge \
  -framework AppKit -framework Security -framework SystemConfiguration -liconv -lresolv \
  -o "$resources/LauncherTemplate"
[[ "$(lipo -archs "$resources/LauncherTemplate")" == arm64 ]]
codesign --force --sign - --timestamp=none "$resources/LauncherTemplate"
codesign --verify --strict "$resources/LauncherTemplate"
iconutil -c icns macOS/Resources/AppIcon.iconset -o "$resources/AppIcon.icns"
cp THIRD_PARTY_NOTICES.md DEPENDENCY_LICENSES.md LICENSE "$resources/"
cp runtime/manifests/gcenx-11.23.json "$resources/Runtime.json"
