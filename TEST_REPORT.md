# Build and test report

## Version 0.2.0 · CI and artifact verification

The [Apple Silicon development build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828684) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828714) workflows completed successfully for source commit `3a44c9ce3db6be65b3af105ebc2ac6534e676de4` on `fix/install-once`.

The Apple Silicon job ran on Darwin arm64, macOS 15.8.3 (24H241), Xcode 16.4 (16F6), and Rust 1.94.0. Its build report records successful Rust tests, the Swift/Rust bridge smoke test, app and launcher architecture/signature checks, a mounted-app inspection, and DMG integrity verification. The companion portable job passed formatting/lint, ARM64 Rust type checking, security audit and source packaging.

The native workflow's Rust results were 1 bridge unit test, 9 engine unit tests, and 11 workflow integration tests passed. It also checked the CLI and C bridge. The tests cover persistent installed-program selection, recovery and legacy-prefix handling, icon resource parsing/conversion, path validation, malformed inputs and cancellation. These tests do not launch the Windows programs.

The uploaded `Converter-arm64-development` artifact (ID `17380282292`) and `mac-build-test-report` artifact (ID `17380137621`) were downloaded. SHA256SUMS verified `Converter-arm64.app.zip`, `Converter-arm64.dmg`, and `Converter-Source.zip`. The app bundle metadata reports version 0.2.0, build 2, and minimum macOS 14.0. `BUILD-STATUS.txt` says development build, ad hoc signature, not notarized. The app archive contains Converter and LauncherTemplate; it contains no VLC executable or Wine runtime. The source archive has 82 entries and no prompt/handoff documents. No app was installed or launched during this inspection.

After the documentation cleanup was merged, main commit `4dc36392f2f490f3cf475434dc6fbb106dce61ba` passed [Apple Silicon development build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50665754466) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50665754436). The corresponding `Converter-arm64-development` artifact (ID `17381069357`) was downloaded. Its SHA256SUMS passed for the app ZIP, DMG and source ZIP. The embedded bundle is version 0.2.0/build 2 with minimum macOS 14.0. The cleaned source archive includes the bug-report issue form and omits the removed prompts and handoff files. No app was installed or launched.

## Owner-reported Windows execution

The project owner reports observing `VLC.exe` running through Wine. This is separate from CI evidence and is not independently reproduced here. No test protocol, logs, exact runtime/version tuple or other compatibility matrix is asserted by that report. It does not establish end-to-end testing of all 0.2.0 changes or broad VLC compatibility.

## Earlier 0.1.0 host-level disk-image inspection

The 2026-12-18 inspection of the earlier 0.1.0 artifact verified its local checksum, `hdiutil verify` result (`VALID`), read-only mount contents, arm64 app/launcher files, app/launcher signatures and clean detach on a Mac mini M4 running macOS 27.2.1 (26B131). `spctl --assess --type execute --verbose` rejected that ad hoc, unnotarized app. The app was not installed or launched, and no Windows fixture or guest was executed. This historical inspection is not evidence that the later 0.2.0 build passes Gatekeeper.

## Remaining verification

GUI behavior, setup and saved-program selection on the exact 0.2.0 artifact, repeated launches after quitting, icon comparison on Finder, Gatekeeper acceptance, x86/x64 fixture execution, relocation, private-copy portability, and operation on a second Mac remain unverified. No universal compatibility, notarization, production readiness or standalone operation is claimed. Follow [the Mac acceptance procedure](docs/MAC_TEST.md) and record results in [COMPATIBILITY.md](COMPATIBILITY.md).
