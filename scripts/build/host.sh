#!/usr/bin/env bash
set -euo pipefail
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
  echo 'Requires native Apple Silicon macOS. No Intel, translated or Linux build is supported.' >&2
  exit 2
fi
[[ "$(sysctl -n hw.optional.arm64)" == 1 && "$(sysctl -in sysctl.proc_translated || true)" != 1 ]] || {
  echo 'Run on Apple Silicon without Rosetta translation of the build shell.' >&2; exit 2;
}
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
for tool in cargo rustc xcrun xcodebuild hdiutil ditto codesign plutil lipo iconutil python3 shasum; do
  command -v "$tool" >/dev/null || { echo "Missing build tool $tool" >&2; exit 2; }
done
[[ "$(rustc -vV)" == *'host: aarch64-apple-darwin'* ]] || { echo 'Install the native Rust toolchain.' >&2; exit 2; }
xcrun --sdk macosx --show-sdk-path >/dev/null
