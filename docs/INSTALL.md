# Installation after Mac verification

For a successful Apple Silicon workflow, download the private **Converter-arm64-development** artifact and unzip it to find Converter-arm64.dmg.

Check its origin, signing report and SHA-256 before opening it. Use an Apple Silicon Mac with an eligible version of macOS. The converter itself is arm64. Actual wrapping and launch with the selected Intel Wine build require Rosetta.

1. Open Converter-arm64.dmg and drag Converter.app into Applications.
2. Eject the disk image and start Converter from Applications.
3. Choose **Wine Runtime** and verify an existing authorized Wine Devel 11.23 installation as described in [RUNTIME.md](RUNTIME.md).
4. Use **New Conversion** with the original Hello fixture before trying software you rely on.

An ad hoc development build may be blocked by Gatekeeper, especially after a download. Stop if macOS rejects the app or runtime. Obtain a trusted signed build or use the local developer workflow on an authorized Mac. Keep Gatekeeper, SIP, antivirus and quarantine protection enabled. Never enter credentials into an untrusted app.

Removing Converter.app does not remove wrappers, Wine or per-app prefixes. Back up saves and review the matching folder under Application Support before manually deleting any app data. Shared wrappers require the exact Wine installation. Linked wrappers also depend on the original Windows files.
