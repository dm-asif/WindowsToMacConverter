# Progress

## 0.2.0 · Current development milestone

The v0.2.0 implementation adds a saved installed-program selection in per-wrapper state, reuses a previous generated wrapper's Wine folder when upgrading, waits for Wine registry creation, locates matching apps after a DMG copy, and extracts a Windows EXE icon before signing with a default-icon fallback. See [the user guide](docs/USER_GUIDE.md) and [changelog](CHANGELOG.md).

The original v0.2.0 implementation passed the [Apple Silicon development build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828684) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828714) workflows at commit `3a44c9ce3db6be65b3af105ebc2ac6534e676de4`. After public-facing documentation and source packaging cleanup, main commit `4dc36392f2f490f3cf475434dc6fbb106dce61ba` also passed the [Apple Silicon build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50665754466) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50665754436) workflows. The latest artifact's checksums and version were verified locally; it is ad hoc signed and not notarized. No app was installed or opened during this verification. Detailed evidence and remaining checks are in [TEST_REPORT.md](TEST_REPORT.md).

The project owner reports observing VLC.exe running through Wine. This is user-reported execution, separate from CI; it does not establish that every v0.2.0 feature has been tested or that other Windows applications work. The project remains experimental. Do not claim universal compatibility, notarization, production readiness or standalone operation.

## 0.1.0 · Historical build and inspection

The earlier 2026-12-18 build passed Apple Silicon CI and a local read-only DMG inspection. Its ad hoc, unnotarized app was rejected by `spctl`; it was not installed or launched, and no Windows guest or fixture was executed. This evidence is not a Gatekeeper result for v0.2.0.

## Current limitations and next evidence

- The pinned Wine Devel 11.23 runtime is external and not included. It requires Rosetta on this Apple Silicon profile; Converter does not install Rosetta or download software.
- Installer classification is heuristic. The user must choose the installed program. MSI, services, drivers, packaged applications, DRM-dependent programs, and Windows ARM64 are unsupported or out of scope.
- CI packaging and user-reported VLC execution do not establish GUI behavior for all applications, complete install-once/upgrade regression coverage, relocation, private-copy portability, or operation on another Mac.
- The v0.2.0 prerelease is ad hoc signed and not notarized. It must not be presented as a trusted or production-ready installer.

Continue with the explicit, consent-based procedure in [docs/MAC_TEST.md](docs/MAC_TEST.md). Record configuration-specific results in [COMPATIBILITY.md](COMPATIBILITY.md); do not infer compatibility from static analysis, a package build, or process exit alone.
