#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p build/fixtures
for arch in x86_64 x86; do
  for kind in console windows; do
    args=(-DTEST)
    if [[ "$kind" == windows ]]; then args+=(-DGUI); fi
    "${ZIG:-zig}" cc -target "$arch-windows-gnu" -nostdlib -fno-stack-protector -Os -s \
      "${args[@]}" tests/fixtures/hello.c -Wl,--entry,entry -Wl,--subsystem,"$kind" \
      -lkernel32 -luser32 -o "build/fixtures/$kind-$arch.exe"
  done
done
