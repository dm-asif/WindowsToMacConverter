# Converter build and test report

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

## Source archive verification

The source ZIP passed CRC verification and contained the same 80 files as the local project revision 6b2821b.
Two independent packaging runs produced byte-identical archives. A clean extraction passed the checks below offline with pre-fetched dependencies.

```text
5064461c8fff8243a8f9e4074bbd158d03ee4fc4ad567a1e6e5d2cab9f431655  Converter-Source.zip
rustc 1.94.0 (4a4ef493e 2026-03-02)
cargo 1.94.0 (85eff7c80 2026-01-15)
Swift version 6.1.2 (swift-6.1.2-RELEASE)
Target: x86_64-unknown-linux-gnu
1.7.12

Rust tests and CLI and C checks from the unpacked project
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling version_check v0.9.5
   Compiling generic-array v0.14.7
    Checking typenum v1.20.1
   Compiling syn v3.0.10
   Compiling serde_core v1.0.230
   Compiling libc v0.2.191
   Compiling getrandom v0.4.4
   Compiling rustix v1.1.6
   Compiling zmij v1.0.23
    Checking cfg-if v1.0.5
    Checking block-buffer v0.10.4
    Checking crypto-common v0.1.7
    Checking bitflags v2.13.2
   Compiling serde_json v1.0.157
    Checking linux-raw-sys v0.12.1
   Compiling serde v1.0.230
    Checking digest v0.10.7
   Compiling serde_derive v1.0.230
    Checking once_cell v1.21.4
    Checking cpufeatures v0.2.17
    Checking fastrand v2.5.0
    Checking itoa v1.0.19
    Checking memchr v2.8.4
    Checking tempfile v3.27.0
    Checking sha2 v0.10.9
   Compiling scroll_derive v0.13.2
    Checking engine v0.1.0 (WindowsToMacConverter/rust/crates/engine)
    Checking scroll v0.13.0
    Checking log v0.4.35
    Checking plain v0.2.3
    Checking bridge v0.1.0 (WindowsToMacConverter/rust/crates/bridge)
    Checking goblin v0.10.7
    Checking cli v0.1.0 (WindowsToMacConverter/rust/crates/cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.12s
   Compiling typenum v1.20.1
   Compiling cfg-if v1.0.5
   Compiling serde_core v1.0.230
   Compiling generic-array v0.14.7
   Compiling crypto-common v0.1.7
   Compiling block-buffer v0.10.4
   Compiling libc v0.2.191
   Compiling bitflags v2.13.2
   Compiling linux-raw-sys v0.12.1
   Compiling getrandom v0.4.4
   Compiling digest v0.10.7
   Compiling zmij v1.0.23
   Compiling rustix v1.1.6
   Compiling fastrand v2.5.0
   Compiling once_cell v1.21.4
   Compiling cpufeatures v0.2.17
   Compiling memchr v2.8.4
   Compiling itoa v1.0.19
   Compiling serde_json v1.0.157
   Compiling tempfile v3.27.0
   Compiling sha2 v0.10.9
   Compiling serde v1.0.230
   Compiling scroll v0.13.0
   Compiling engine v0.1.0 (WindowsToMacConverter/rust/crates/engine)
   Compiling plain v0.2.3
   Compiling log v0.4.35
   Compiling goblin v0.10.7
   Compiling bridge v0.1.0 (WindowsToMacConverter/rust/crates/bridge)
   Compiling cli v0.1.0 (WindowsToMacConverter/rust/crates/cli)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 11.62s
     Running unittests src/lib.rs (work/clean-target/debug/deps/bridge-b4372f1193368e8d)

running 1 test
test tests::ownership_and_cancel ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (work/clean-target/debug/deps/converter_dev-c31331f875da7d13)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (work/clean-target/debug/deps/engine-7c524c4f2659a0dd)

running 2 tests
test package::tests::estimate_separates_source_and_overhead ... ok
test package::tests::bundle_layout_integrity_and_manifest ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/workflow.rs (work/clean-target/debug/deps/workflow-a518e0b81064bd9d)

running 12 tests
test cancel_before_work_and_no_clobber ... ok
test delay_load_and_missing_dll ... ok
test estimates_refuse_output_in_source ... ok
test compare_real_win32_fixtures_with_goblin ... ok
test export_requires_apple_silicon ... ok
test excessive_section_count_and_directory_depth_are_rejected ... ok
test rejects_traversal_links_and_special_names ... ok
test rejects_untrusted_runtime_and_invalid_request ... ok
test streamed_hash_can_be_cancelled_after_start ... ok
test truncations_and_overflow ... ok
test unsupported_guests_and_installer ... ok
test mutated_headers_do_not_panic ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

   Doc-tests bridge

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests engine

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling syn v3.0.10
   Compiling serde_derive v1.0.230
   Compiling serde v1.0.230
   Compiling engine v0.1.0 (WindowsToMacConverter/rust/crates/engine)
   Compiling cli v0.1.0 (WindowsToMacConverter/rust/crates/cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.91s
CLI, independent hashes, metadata and negative cases passed
   Compiling bridge v0.1.0 (WindowsToMacConverter/rust/crates/bridge)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.37s
C bridge analysis, progress, cancellation and string release passed

Clippy on the Apple Rust target, no SDK link
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.27
   Compiling quote v1.0.47
   Compiling libc v0.2.191
   Compiling version_check v0.9.5
   Compiling generic-array v0.14.7
   Compiling syn v3.0.10
    Checking typenum v1.20.1
   Compiling serde_core v1.0.230
    Checking cfg-if v1.0.5
   Compiling rustix v1.1.6
   Compiling zmij v1.0.23
   Compiling getrandom v0.4.4
    Checking crypto-common v0.1.7
    Checking block-buffer v0.10.4
    Checking errno v0.3.15
   Compiling serde v1.0.230
   Compiling serde_json v1.0.157
    Checking bitflags v2.13.2
    Checking digest v0.10.7
   Compiling serde_derive v1.0.230
    Checking cpufeatures v0.2.17
    Checking itoa v1.0.19
    Checking memchr v2.8.4
    Checking fastrand v2.5.0
    Checking once_cell v1.21.4
    Checking tempfile v3.27.0
    Checking sha2 v0.10.9
   Compiling scroll_derive v0.13.2
    Checking scroll v0.13.0
    Checking log v0.4.35
    Checking plain v0.2.3
    Checking goblin v0.10.7
    Checking engine v0.1.0 (WindowsToMacConverter/rust/crates/engine)
    Checking bridge v0.1.0 (WindowsToMacConverter/rust/crates/bridge)
    Checking cli v0.1.0 (WindowsToMacConverter/rust/crates/cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.89s

Optimized developer build on Linux
   Compiling version_check v0.9.5
   Compiling proc-macro2 v1.0.107
   Compiling generic-array v0.14.7
   Compiling unicode-ident v1.0.27
   Compiling typenum v1.20.1
   Compiling quote v1.0.47
   Compiling serde_core v1.0.230
   Compiling libc v0.2.191
   Compiling cfg-if v1.0.5
   Compiling getrandom v0.4.4
   Compiling rustix v1.1.6
   Compiling zmij v1.0.23
   Compiling syn v3.0.10
   Compiling crypto-common v0.1.7
   Compiling block-buffer v0.10.4
   Compiling serde v1.0.230
   Compiling serde_json v1.0.157
   Compiling bitflags v2.13.2
   Compiling linux-raw-sys v0.12.1
   Compiling serde_derive v1.0.230
   Compiling digest v0.10.7
   Compiling memchr v2.8.4
   Compiling cpufeatures v0.2.17
   Compiling once_cell v1.21.4
   Compiling fastrand v2.5.0
   Compiling itoa v1.0.19
   Compiling tempfile v3.27.0
   Compiling sha2 v0.10.9
   Compiling engine v0.1.0 (WindowsToMacConverter/rust/crates/engine)
   Compiling bridge v0.1.0 (WindowsToMacConverter/rust/crates/bridge)
   Compiling cli v0.1.0 (WindowsToMacConverter/rust/crates/cli)
    Finished `release` profile [optimized] target(s) in 17.18s

RustSec audit of the original lockfile
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1659 security advisories (from work/advisory-db)
    Updating crates.io index
    Scanning ../WindowsToMacConverter/rust/Cargo.lock for vulnerabilities (40 crate dependencies)

Independent original-archive check and corruption test
Archive and tree matched. 1030448596 bytes in 6198 entries. e7c8e6a68e818e3083dee81d3e9506f48ee97b76df51e120bf4982bd4cfa376c
Full runtime matched and a same-size one-byte edit to a separate copy was rejected.

Rebuilt CLI runtime result
{
  "data": {
    "bytes": 1030448596,
    "integrity": "matched",
    "profile": {
      "archive_sha256": "65b8b5c9a3efce2c9048e3f1210d2e16800266fd641b4ed608a74332fad23a40",
      "components": [
        "bin/wine",
        "bin/wineserver",
        "lib/wine/x86_64-unix/ntdll.so",
        "lib/wine/i386-windows/kernel32.dll",
        "lib/wine/x86_64-windows/kernel32.dll",
        "lib/wine/x86_64-windows/wineboot.exe",
        "lib/GStreamer.framework"
      ],
      "entry_count": 6198,
      "guests": [
        "x86",
        "x86_64"
      ],
      "license": "Wine LGPL-2.1-or-later plus third-party components. Redistribution not cleared.",
      "macos_host": "x86_64",
      "minimum_macos": "10.15",
      "name": "Wine Devel",
      "requires_rosetta": true,
      "schema": 1,
      "source": "https://github.com/Gcenx/macOS_Wine_builds/releases/download/11.23/wine-devel-11.23-macos-x64.tar.xz",
      "status": "Static inspection only. Apple Silicon launch pending.",
      "tree_bytes": 1030448596,
      "tree_sha256": "e7c8e6a68e818e3083dee81d3e9506f48ee97b76df51e120bf4982bd4cfa376c",
      "version": "11.23"
    }
  },
  "ok": true
}

Rebuilt CLI analysis of the Win32 GUI fixture
{
  "data": {
    "architecture": "x86_64",
    "blockers": [],
    "entries": 1,
    "entry": "windows-x86_64.exe",
    "exports": [],
    "format": "PE32+",
    "imports": [
      {
        "delayed": false,
        "dll": "kernel32.dll",
        "functions": [
          "ExitProcess"
        ],
        "resolution": "Wine candidate"
      },
      {
        "delayed": false,
        "dll": "user32.dll",
        "functions": [
          "MessageBoxA"
        ],
        "resolution": "Wine candidate"
      }
    ],
    "indicators": [],
    "input_bytes": 3072,
    "name": "windows-x86_64",
    "recommendation": "Wine Devel 11.23 · Rosetta · default graphics · experimental",
    "resources": [],
    "sha256": "13e8d4c3a0296d106bc43a53c967ace3239f8384a851c02c9d8a0583b2accc5a",
    "status": "Analysis complete",
    "subsystem": "GUI",
    "subsystem_id": 2,
    "unresolved": [],
    "warnings": [
      "Only this EXE will be included. Choose its folder to include DLLs and resources.",
      "Static imports cannot show every dependency. Wine is not a sandbox."
    ]
  },
  "ok": true
}

Local converter measurements
Linux x86_64 release CLI, wall-clock including process startup
analyze 20 runs, median 1.63 ms, min 1.16 ms, max 3.47 ms
inspect-runtime 3 runs, median 1229.71 ms, min 1016.31 ms, max 1523.82 ms
runtime matched 1030448596 bytes
Max child RSS 11392 KiB
Child CPU seconds total 2.716 user / 1.048 system
```
