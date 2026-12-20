# Converter architecture · 2026-12-18

The converter is a native arm64 SwiftUI application on macOS 14 or later. An independent arm64 launcher runs in each generated bundle. Wine is a separate process. The Windows program stays PE code. See [research](RESEARCH.md) for upstream evidence and [feasibility](FEASIBILITY.md) for the verification boundary.

## Trust boundaries and flow

1. A file means one portable EXE or setup EXE. A folder includes the whole payload with exactly one EXE. Rust checks paths, bounds enumeration and resolves metadata without invoking Wine. Parsing uses checked file offsets and caps work. Confirmed observations stay separate from indicators and unresolved imports.
2. The CLI and versioned C bridge share the same engine and JSON responses. The caller owns input bytes. Rust owns each returned UTF-8 C string until the matching release call. One serial worker per UI process uses cancellation and progress counters. Panics are contained at the boundary. No foreign callback can outlive its owner.
3. Pin a specific distribution and inspect local bytes with a compiled trust anchor. Never accept a command, shell fragment or arbitrary host executable from the payload. Require an exact match again at launch. No silent downloads or capability guesses.
4. Stage a bundle in a private, random directory on the destination volume. Reserve logical space conservatively before writing. Copy with cancellation and try filesystem cloning on macOS. Check the staged executable against the reviewed hash. Publish only completed products and never overwrite existing files. The DMG path adds an Applications link, builds a compressed image, verifies and inspects it on macOS.
5. The Swift launcher prompts before the engine starts Wine. Use per-wrapper identifiers for writable Application Support data, an independent prefix and local logs. Keep signed resources immutable. No entrypoint, host program, working directory or prefix is chosen by arbitrary shell text. A process exit is evidence about that run only.
6. GitHub Actions and the same local release script require real arm64 macOS for Xcode, codesign, hdiutil and mounting. Linux checks the engine, source and fixtures. Neither a dry run nor cross-target checking establishes release success.

## Install once

The signed manifest distinguishes setup from portable execution. The launch-only ABI accepts planning, selection and explicit execution actions. Per-wrapper state under `Runs/<run ID>/entrypoint.json` is atomically replaced before setup and on target selection. It records the source digest and the installed EXE’s relative path and digest. An upgrade verifies the old manifest and matching payload before reusing its run ID. The new bundle gets its own identity. The launcher checks the selected file in the same prefix again before starting Wine. Content changes, absence and interrupted installations lead to explicit selection, with an independent confirmation for setup retry. Wine folder and log data have the same user privileges as the guest.

The resource reader follows bounded PE icon tables and passes one reconstructed image to macOS sips and iconutil during staging. It never executes the icon source. Finder reads the resulting AppIcon.icns in the sealed bundle.

## Boundaries for extension

The engine groups input/storage, analysis, runtime validation, package orchestration and launching as modules. The bridge and the developer client are separate crates. The runtime profile fixes allowed guest CPUs, paths and compatibility strategy. A new profile needs its own source audit, test matrix and integrity pins. Add graphics overrides or additional dependency recipes only after verification. Examples of deferred scope include automatic registry repair, MSI and D3D12 profiles.
