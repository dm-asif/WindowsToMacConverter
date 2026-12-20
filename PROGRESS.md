# Progress

## 0.2.0 · Install once and EXE icons

Added a persistent installed-program choice, upgrade of a previous wrapper using its existing Wine folder, a wait for delayed registry creation, app lookup after a DMG copy and EXE icon extraction before signing. No Wine payload is included. See the latest test notes and [Mac checks](docs/MAC_TEST.md). A native build alone cannot prove a Windows installer works.

## 0.1.0 · Historical snapshot, 2026-12-18

## Last verified milestone

The Linux x86_64 host completed static analysis on four project-built Windows executables. Fifteen Rust tests and the independent C and CLI checks passed. The runtime archive, extracted inventory and single-byte corruption test were verified. ARM64-specific Rust compiled through Clippy type checking. See [the test report](TEST_REPORT.md).

## Implemented

* Local project initialized, source and research documented. Locked Rust workspace with engine, C static bridge and developer CLI. Original Win32 GUI and console fixtures for x86 and x64.
* PE inspection, import hints, basic blockers, resource type detection, runtime anchoring, streaming SHA-256, path controls, conservative storage model, cancellation and transactional bundle assembly. All supported modes share the engine.
* Native SwiftUI source, launch consent, prefix setup, local logs, APFS fallback, image verification and app metadata. Xcode project, icon, developer signing and optional Developer ID release workflow. These paths require a Mac.
* Read-only CI permissions, locked toolchains, tests, dependency inventory, notices, shell release automation, reproducible source ZIP and Mac test instructions.

## Blockers and next verification

No Apple SDK, Xcode, hdiutil, codesign, Apple Silicon host, configured GitHub project or physical M4 session was available. CI was authored only. No signing keys were used. Run [the build](docs/BUILD.md), then the [M4 procedure](docs/MAC_TEST.md). Record signed artifact hashes, actual Gatekeeper assessments, execution evidence and storage measurements here and in COMPATIBILITY.md. The private runtime copy is experimental and cannot be labeled standalone until a second eligible Mac passes without Converter or shared Wine.

## Known limitations

* One portable EXE per operation. No reliable installer classification, MSI, services, drivers, packaged apps, anti-cheat, multi-EXE selection or registry automation. Resource type detection does not extract product strings or icons. DLL hints are direct, unverified and incomplete. No dependency installation, game profiles, backend switching or automatic fixes.
* One exact Wine specimen. No approved redistributable runtime, installer, dependency cache, updater, rollback, shared-runtime removal, external prefix selector or advanced configuration. Rosetta is a system requirement. The Windows ARM64 path is blocked. Newer macOS releases need a fresh evaluation.
* No native execution or visual confirmation. SwiftUI compile issues, Gatekeeper rejection, dylib lookup, signing and mounted image behavior remain possible. A canceled job can wait for an in-flight system call or a safe detach. Crash recovery is manual. Launch history is local and does not grade functionality.
* No verified converter app, installer, standalone sample or compatibility claims. The release remains in development.
