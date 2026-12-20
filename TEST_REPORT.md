# Converter build and test report

## First real CI build and local artifact inspection · 2026-12-18

One push to `main` at source revision `5d6754a4db8e13a5890308e9db65496c45948026` produced successful [Apple Silicon development build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50261030422) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50261030427) workflows in the private [WindowsToMacConverter repository](https://github.com/dm-asif/WindowsToMacConverter). Both completed with conclusion `success`.

### CI evidence

The macOS workflow host was Darwin arm64, macOS 15.8.3 (24H241), Xcode 16.4 (16F6), Rust 1.94.0. The build, Swift/Rust bridge smoke test, mounted-app signature and architecture checks, and DMG integrity verification passed. Both the app executable and `LauncherTemplate` were arm64.

The Engine and security workflow passed Rust tests (15 passed), formatting and lint, ARM64 Rust type checking, security audit, and source packaging. The CI report records the 15 Rust tests; the build report records bridge and app packaging checks.

The uploaded `Converter-arm64-development` artifact was downloaded and inspected locally. Its files are `Converter-arm64.dmg`, `Converter-arm64.app.zip`, `Converter-Source.zip`, `BUILD-STATUS.txt`, and `SHA256SUMS`. The manifest checksums verified locally. `BUILD-STATUS.txt` explicitly identifies a development build, ad hoc signed, and not notarized. The artifact contains a DMG; no sample converted app was generated.

### Local host-level DMG inspection (not application acceptance)

On the local Mac mini (Mac16,10, Apple M4, 16 GB, macOS 27.2.1 (26B131)), the downloaded DMG checksum passed and `hdiutil verify` reported `VALID`. A read-only mount showed the Applications shortcut, valid `Info.plist` and icon, arm64 app and launcher binaries, and valid app and launcher signatures. The volume detached cleanly. `spctl --assess --type execute --verbose` rejected the ad-hoc, unnotarized app.

No app installation, app launch, guest launch, or Windows fixture execution was attempted. This local inspection verifies the downloaded disk image and mounted bundle only; it is not a physical compatibility test or user acceptance. GUI behavior, Gatekeeper acceptance, Wine execution, console/GUI fixture results, relocation, and standalone compatibility remain unverified. Security remains enabled. This development build is not release-ready or notarized.

## Previous Linux-only baseline (before the first real CI build)

**2026-12-18 UTC · Development snapshot · End-to-end proof pending**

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
