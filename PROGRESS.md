# Progress · 2026-12-18

## First real CI build and local artifact inspection

One push to `main` at source revision `5d6754a4db8e13a5890308e9db65496c45948026` produced two successful workflows in the private [WindowsToMacConverter repository](https://github.com/dm-asif/WindowsToMacConverter): [Apple Silicon development build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50261030422) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50261030427). Both completed with conclusion `success`.

The macOS workflow ran on Darwin arm64, macOS 15.8.3 (24H241), Xcode 16.4 (16F6), and Rust 1.94.0. Build, Swift/Rust bridge smoke test, mounted-app signature and architecture checks, and DMG integrity verification passed. The app executable and `LauncherTemplate` were arm64. Portable checks passed Rust tests (15), formatting and lint, ARM64 Rust type checking, security audit, and source packaging.

The `Converter-arm64-development` artifact was downloaded and inspected locally. It contains `Converter-arm64.dmg`, `Converter-arm64.app.zip`, `Converter-Source.zip`, `BUILD-STATUS.txt`, and `SHA256SUMS`; the checksums verified locally. Build status identifies it as a development build with an ad hoc signature and no notarization. The artifact includes a DMG; no sample converted app was generated.

Separately, the downloaded DMG checksum passed on the local Mac mini (Mac16,10, Apple M4, 16 GB, macOS 27.2.1 (26B131)). `hdiutil verify` reported `VALID`. A read-only mount showed the Applications shortcut, valid `Info.plist` and icon, arm64 app and launcher binaries, and valid app and launcher signatures; the volume detached cleanly. `spctl --assess --type execute --verbose` rejected the ad-hoc, unnotarized app. This was host-level artifact inspection only: the app was not installed or launched, no guest or Windows fixture was executed, and no compatibility or user-acceptance testing was performed.

GUI behavior, Gatekeeper acceptance, Wine execution, console/GUI fixture results, relocation, and standalone compatibility remain unverified. Keep security enabled; this is not a release-ready or notarized build.

## Previous status snapshot (before the first real CI build)

The following status was recorded before the CI run and local artifact inspection above.

### Last verified milestone

The Linux x86_64 host completed static analysis on four project-built Windows executables. Fifteen Rust tests and the independent C and CLI checks passed. The runtime archive, extracted inventory and single-byte corruption test were verified. ARM64-specific Rust compiled through Clippy type checking. See [the test report](TEST_REPORT.md).

### Implemented

* Local project initialized, source and research documented. Locked Rust workspace with engine, C static bridge and developer CLI. Original Win32 GUI and console fixtures for x86 and x64.
* PE inspection, import hints, basic blockers, resource type detection, runtime anchoring, streaming SHA-256, path controls, conservative storage model, cancellation and transactional bundle assembly. All supported modes share the engine.
* Native SwiftUI source, launch consent, prefix setup, local logs, APFS fallback, image verification and app metadata. Xcode project, icon, developer signing and optional Developer ID release workflow. These paths require a Mac.
* Read-only CI permissions, locked toolchains, tests, dependency inventory, notices, shell release automation, reproducible source ZIP and Mac test instructions.

### Blockers and next verification

No Apple SDK, Xcode, hdiutil, codesign, Apple Silicon host, configured GitHub project or physical M4 session was available. CI was authored only. No signing keys were used. Run [the build](docs/BUILD.md), then the [M4 procedure](docs/MAC_TEST.md). Record signed artifact hashes, actual Gatekeeper assessments, execution evidence and storage measurements here and in COMPATIBILITY.md. The private runtime copy is experimental and cannot be labeled standalone until a second eligible Mac passes without Converter or shared Wine.

### Known limitations

* One portable EXE per operation. No reliable installer classification, MSI, services, drivers, packaged apps, anti-cheat, multi-EXE selection or registry automation. Resource type detection does not extract product strings or icons. DLL hints are direct, unverified and incomplete. No dependency installation, game profiles, backend switching or automatic fixes.
* One exact Wine specimen. No approved redistributable runtime, installer, dependency cache, updater, rollback, shared-runtime removal, external prefix selector or advanced configuration. Rosetta is a system requirement. The Windows ARM64 path is blocked. Newer macOS releases need a fresh evaluation.
* No native execution or visual confirmation. SwiftUI compile issues, Gatekeeper rejection, dylib lookup, signing and mounted image behavior remain possible. A canceled job can wait for an in-flight system call or a safe detach. Crash recovery is manual. Launch history is local and does not grade functionality.
* No verified converter app, installer, standalone sample or compatibility claims. The release remains in development.
