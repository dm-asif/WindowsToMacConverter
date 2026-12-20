# Converter build and test report

## 0.2.0 development checks

On Linux, scripts/test/check.sh passed 21 Rust tests plus the CLI and C bridge checks. Clippy type-checked all Rust targets for Apple Silicon. The Swift frontend parsed the macOS sources. New tests exercise restart after setup, repeated launch selection, missing or replaced files, a legacy prefix, hash mismatch, links, delayed registry creation, malformed PE icon data, group mapping, DIB and PNG representations. Static analysis found usable icon data in Wine’s i386 regedit, notepad and cmd executables. No guest was run.

The macOS suite adds a Finder icon conversion test. Consult the Actions log for native results. Actual setup, two subsequent runs after quitting, and comparison of the exported Finder icon on a real Mac are still manual checks.

## Historical 0.1.0 snapshot · 2026-12-18 UTC

The real launch and installation requirements are open. The available host was Debian GNU/Linux 13, x86_64. No macOS runner executed this project. Nothing has been signed, notarized, mounted or physically tested.

## Observed results

| Check | Evidence |
|---|---|
| Rust 1.94.0 · Linux release | Workspace compiled with the lockfile. The resulting CLI and test libraries are developer tools only. |
| Automated Rust tests | 15 passed, 0 failed. One bridge test, two package tests and twelve integration tests. |
| Safety and malformed inputs | Bad signatures and offsets, sampled truncations, header mutations, excessive sections and depth, link rejection, traversal, no overwrite, unsupported architectures, wrong runtime, pre-cancel and cancellation during a sparse 1 GiB stream. |
| PE analysis | Four original EXEs from Zig 0.14.1. Goblin 0.10.7 agreed on bitness and imported symbols. Separate CLI checks compared hashes with Python hashlib. Delay imports and DLL placement were tested with mutated fixture data. No EXE ran. |
| Bundle logic | Temporary filesystem tests exercised three layout modes, manifest validation, payload integrity, no modification of the source and logical space calculations. The launcher header in that test is synthetic. It cannot demonstrate a usable app. |
| C ABI | Independently compiled C client linked to the Rust static library and verified MessageBoxA, progress, cancellation and string disposal. |
| Runtime | SHA-256 of the Gcenx 11.23 archive matched GitHub's asset digest. An independent archive inventory and the Rust checker agreed on 6,198 entries and 1,030,448,596 data bytes. A same-size one-byte edit to a separate copy of the Wine loader was rejected. No Wine binary ran. |
| Rust formatting and lint | cargo fmt and Clippy with warnings denied passed on Linux. Clippy also type-checked all Rust targets against aarch64-apple-darwin. No Mac link was attempted. |
| Swift and Xcode metadata | Swift 6.1.2 frontend parsed the UI, launcher and bridge smoke source with an arm64 macOS 14 target. OpenStep parser read the project. Scheme XML, plist, project file references and all ten icon dimensions passed static checks. No SwiftUI or AppKit type checking took place. |
| CI and dependencies | actionlint 1.7.12 passed both workflows. cargo-audit 0.23.0 exited successfully against 1,659 advisories for the 40-package lockfile, including three workspace packages. No known vulnerability was reported. This is a point-in-time dependency check, not a security certification. |
| Platform refusal | Running scripts/release/build-arm64.sh on Linux returned status 2 and refused the build. A CLI export on Linux was rejected. |
| Performance | See docs/PERFORMANCE.md. The measurements refer only to the Linux developer CLI. |

RustSec database revision for this run was 79da0be5562ad9d0ef2455b2ec0144c376375db4. The SBOM covers the 37 locked external Cargo packages across all test and platform targets. It excludes the external Wine distribution. See runtime/licenses/README.md.

## Unverified

The converter GUI, Swift bridge on macOS, native launcher, Rosetta probe, Wine prefix initialization, Windows program output, Apple Silicon graphics, signing, notarization, Gatekeeper assessment, APFS cloning, DMG creation and mounting, relocation, persistence and standalone operation all remain pending. There is no Converter-arm64.dmg, Converter.app or Sample-Windows-App-Converted.dmg. No CI run or physical result is implied by the source or tests.

Follow docs/BUILD.md and docs/MAC_TEST.md. Preserve logs from the build and attach real device observations before changing the release status.
