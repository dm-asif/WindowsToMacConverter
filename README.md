# WindowsToMacConverter

**Experimental Apple Silicon macOS wrapper builder · version 0.2.0**

WindowsToMacConverter is an offline-first SwiftUI application with a Rust analysis and packaging engine. It packages selected Windows executables in macOS app bundles and disk images configured to start the Windows program through a separately supplied Wine runtime. The EXE remains Windows machine code: this is compatibility wrapping, not native translation, and compatibility depends on Wine and the program.

## Download status

**There is no public release download yet.** The verified 0.2.0 development artifact is currently available only from its private [Apple Silicon Actions run](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828684), and is ad hoc signed and not notarized. It is not a trusted public installer. Keep macOS security protections enabled; if Gatekeeper rejects a build, stop.

## What it supports

- Analyze one portable EXE or a folder containing exactly one EXE without executing it.
- Package x86 or x64 Windows programs and setup EXEs for a Wine-based launch workflow. Windows ARM64 is not supported. An installer workflow requires user interaction and a separate choice of the installed program.
- Save the selected installed program and its digest in per-wrapper state alongside the Wine prefix so later launches reopen that program instead of repeating setup.
- Upgrade a previous generated installer wrapper while reusing its local Wine folder.
- Extract the primary Windows EXE icon for Finder before signing. An optional icon EXE can be selected; if no usable icon is found, the Converter icon is used.
- Export an app or a DMG containing the app and an Applications shortcut.

The app and launcher are arm64. The current profile targets Apple Silicon Macs on macOS 14 through 27; macOS 14 is the declared deployment minimum, not a claim that every OS/device/runtime combination has been tested. The pinned Wine Devel 11.23 candidate is supplied separately and runs as an x86_64 macOS process, so Rosetta is required. Converter neither includes nor installs Wine or Rosetta. Rosetta setup must follow Apple's normal system flow and user consent. See [runtime prerequisites](docs/RUNTIME.md).

## Status and evidence

The 0.2.0 app and DMG were built successfully by the [Apple Silicon workflow](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828684) at commit `3a44c9ce3db6be65b3af105ebc2ac6534e676de4`. The companion [Engine and security workflow](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828714) also succeeded. CI checks include Rust tests, lint/formatting, ARM64 Rust type checking, native app/bridge packaging checks, signatures, architectures and DMG integrity. The artifact checksums and embedded version were verified after download. These are build and packaging checks, not broad Windows-application compatibility tests.

The project owner reports observing `VLC.exe` running through Wine. That is a user-reported observation, not an automated CI result or an independently reproduced test. It does not establish that every 0.2.0 feature has been tested end to end. The included project-built test fixtures have not been run as Windows programs. See the [test report](TEST_REPORT.md) and [compatibility register](COMPATIBILITY.md).

This is experimental software, not production-ready or universally compatible. Wine runs with the user's account privileges and can access user files. Do not run untrusted programs. There is no approved Wine redistribution grant, and Wine is not included.

## Install and use

No public installer is available yet. Do not use the private Actions artifact as a public download. When an appropriately trusted build is available, follow [installation guidance](docs/INSTALL.md) and keep Gatekeeper, SIP and other macOS protections enabled. If macOS rejects an app or runtime, stop rather than weakening system security.

The [user guide](docs/USER_GUIDE.md) covers portable EXEs, setup installers, **Install once**, reopening an app, upgrading an older wrapper, EXE icons and export modes. An installer does not become a working Mac app simply because packaging succeeded; select and verify its installed Windows program explicitly.

## Build and contribute

Build the native app only on an Apple Silicon Mac with Xcode and the pinned Rust toolchain. See [build instructions](docs/BUILD.md). Portable checks use `scripts/test/check.sh`; they do not execute Windows fixtures. CI workflows check their host architecture before native packaging.

Rust stays behind the versioned C ABI, and SwiftUI operations that may block run away from the main thread. The [architecture](ARCHITECTURE.md), [security model](SECURITY.md), [test report](TEST_REPORT.md), [runtime notes](docs/RUNTIME.md), and [limitations](docs/KNOWN_LIMITATIONS.md) describe design decisions and evidence.

Use the GitHub **Bug report** issue form for reproducible problems. Include the Converter version, macOS version/build and hardware, Wine version, exact steps and observed result. Review and redact logs before sharing; do not attach Windows EXEs, Wine binaries, credentials, private paths or unredacted logs.

## Licensing

Original Converter code and project assets are all rights reserved; no public redistribution license has been selected. Making this repository visible does not grant a license to reuse or redistribute its original material. Third-party components retain their own terms; see [LICENSE](LICENSE), [third-party notices](THIRD_PARTY_NOTICES.md) and [dependency notices](DEPENDENCY_LICENSES.md). No combined Wine redistribution clearance has been established.

## Project notes

See [CHANGELOG.md](CHANGELOG.md) for the concise version history. Do not infer tested behavior from plans, static analysis, a successful process exit, or a successful package build.
