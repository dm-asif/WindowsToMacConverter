# Feasibility notes · 2026-12-18 snapshot

This document records the initial 2026-12-18 feasibility assessment, not the current build state. Since then, an Apple Silicon v0.2.0 development build and associated CI checks have succeeded; see [TEST_REPORT.md](TEST_REPORT.md). This historical assessment must not be used to claim that no Mac build exists.

At the time, the available machine was Linux x86_64 and lacked macOS, Xcode, Apple SDKs, codesign and hdiutil. No downloaded Wine component or Windows program was executed. Static research and tests are recorded separately in [RESEARCH.md](RESEARCH.md) and [TEST_REPORT.md](TEST_REPORT.md).

The candidate runs an Intel host process via Rosetta and targets x86_64 and WoW64 x86 PE inputs. Windows ARM64 requires a different proven path. The smallest meaningful proof requires a real generated wrapper to execute our console fixture, return its expected marker, and show a working Win32 dialog in a second test on Apple Silicon. Verify a read-only disk image and move the app to Applications. Repeat after restart and removal of the converter. A shared installation of Wine alone cannot establish standalone portability.

Open risks include Gatekeeper assessment of upstream components, Rosetta availability, relative Mach-O dependencies, prefix startup and disk growth, file normalization, graphics support, and redistribution rights. A failed assessment is a stop condition. See [the Mac procedure](docs/MAC_TEST.md). No native translation, app compatibility, performance or distribution readiness is asserted.
