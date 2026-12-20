# Installation

## Version 0.2.0 development prerelease

Download the [versioned v0.2.0 release](https://github.com/dm-asif/WindowsToMacConverter/releases/tag/v0.2.0) or its [direct Apple Silicon DMG](https://github.com/dm-asif/WindowsToMacConverter/releases/download/v0.2.0/Converter-0.2.0-arm64.dmg). This is a development build, ad hoc signed and not notarized; it is not an official production-ready installer. Keep Gatekeeper and other macOS protections enabled. If macOS rejects an app or runtime, stop.

## When a trusted build is available

Use an Apple Silicon Mac running a supported macOS version. Check the release notes, source revision, signing status and published SHA256SUMS before opening the disk image. The converter is arm64; the current x86_64 Wine profile requires Rosetta. Converter does not include Wine or install Rosetta.

1. Verify the downloaded file with the publisher's matching SHA256SUMS.
2. Open the DMG only if macOS accepts it under its normal security policy. Drag `Converter.app` to Applications, eject the image, then launch it from Applications.
3. If macOS blocks the app or the external Wine runtime, do not bypass the warning or disable security. Stop and obtain a properly trusted build or contact the maintainer.
4. Follow [runtime prerequisites](RUNTIME.md) to review and verify a separately obtained Wine runtime. Never download a runtime from an untrusted source.
5. Start with a trusted, disposable test application and follow the consent-based steps in the [user guide](USER_GUIDE.md). Review the [Mac acceptance procedure](MAC_TEST.md) before relying on a conversion.

Removing Converter.app does not remove generated wrappers, Wine or per-app prefixes. Back up saves and review the matching Application Support folder before deleting app data. Shared wrappers require the same verified Wine installation; linked wrappers also depend on the original Windows files.
