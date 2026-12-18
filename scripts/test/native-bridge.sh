#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source scripts/build/host.sh
xcrun --sdk macosx swiftc -target arm64-apple-macosx14.0 -import-objc-header macOS/Bridge.h \
 tests/integration/BridgeSmoke.swift -L build/rust/aarch64-apple-darwin/release -lbridge \
 -framework Security -framework SystemConfiguration -liconv -lresolv -o build/BridgeSmoke
build/BridgeSmoke tests/fixtures/windows-x86_64.exe
