# Developer build and CI

## Apple Silicon development artifact

Use a native arm64 login session on macOS 14–27 with a compatible full Xcode installation selected, license and first-launch setup completed, Apple command-line tools, Python 3 and native rustup. No paid account is necessary for ad hoc builds. The project pins Rust 1.94.0. The release tool checks uname, sysctl, rustc host and Apple tools. Use a local APFS volume. The project and C bridge target macOS 14.0. Xcode and macOS combinations still require verification.

From the extracted WindowsToMacConverter directory run these commands.

```sh
rustup toolchain install 1.94.0 --profile minimal --component rustfmt,clippy
./scripts/release/build-arm64.sh
```

The Xcode project is macOS/Converter.xcodeproj and the shared scheme is Converter. The shell build phase compiles the locked Rust static library and CLI, compiles the launcher with swiftc, generates AppIcon.icns and copies resources. Xcode links the SwiftUI target. The build phase needs access to Cargo and the project build folder. Review the shell scripts before building third-party changes. Product display name is configurable in macOS/Converter.xcconfig. Do not change the product filename without updating scripts.

The release command checks the Rust suite, compiles Release via xcodebuild, verifies both executable architectures with lipo, signs the launcher template then the app, verifies code signatures and runs the Swift-to-Rust smoke test. It uses ditto to preserve Mac metadata in the ZIP. It creates an HFS+ UDZO image with hdiutil, verifies and attaches it read-only, checks the mounted app, verifies the Applications link and detaches. It creates the source ZIP and checks hashes. Each run uses unique build and dist subdirectories to avoid replacing prior products. Developer build trees and partial output after failures may remain in build and dist. Only use a run with an exit status of zero and a verified SHA256SUMS. Eject any remaining test volume before cleaning a failed build.

| Expected under dist/arm64.* | Contents |
|---|---|
| Converter-arm64.app.zip | Converter.app with Mac metadata |
| Converter-arm64.dmg | Disk image with app and Applications shortcut |
| Converter-Source.zip | Rebuildable project and four original fixtures |
| Build-Test-Report.txt and BUILD-STATUS.txt | Host, tests, verification and signing status |
| SHA256SUMS | Checksums for the three archives |
| app-notary.json and dmg-notary.json | Only with successful configured submission |

## CI

The Apple Silicon workflow runs on pushes and manual dispatch; it first verifies that the macOS runner is arm64. The Engine and security workflow runs on pushes, pull requests and manual dispatch, using Ubuntu for portable checks and the ARM64 Rust type check. Both workflows use read-only repository permissions and do not install Wine or execute Windows programs. They build CI artifacts only; they do not change repository visibility or publish GitHub Releases. GitHub artifacts require repository access and expire according to GitHub's retention policy.

The initial v0.2.0 source-build runs were [Apple Silicon development build](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828684) and [Engine and security](https://github.com/dm-asif/WindowsToMacConverter/actions/runs/50661828714), both at commit `3a44c9ce3db6be65b3af105ebc2ac6534e676de4`. The current release assets are built from the reviewed main-branch source revision identified in `TEST_REPORT.md`; the build is ad hoc signed and not notarized. Use only the tagged release assets and their matching SHA256SUMS, not expiring Actions artifacts.

## Signing

Ad hoc signing is the default. It does not establish a trusted origin. To use a Developer ID Application certificate already present in the local keychain, set DEVELOPER_ID to the complete signing identity. To authorize submissions of **the converter only** to Apple, also set NOTARY_PROFILE to an existing notarytool keychain profile. With this option the script submits the signed app archive, checks Accepted, staples, validates, assesses, packages, submits the signed disk image and validates its ticket. Keep credentials in Keychain. Do not include them in files or logs. Verify the real results before distribution. Windows wrappers are always ad hoc and remain local. Runtime signing and nested component entitlements require separate review.

## Portable work

Run scripts/test/check.sh on Linux with rustup, Python 3 and a C compiler. For a type check of the macOS-specific Rust paths, install the aarch64-apple-darwin rust-std target with rustup and use the command below. No Apple linking takes place.

```sh
cargo clippy --manifest-path rust/Cargo.toml --locked --workspace --all-targets --target aarch64-apple-darwin -- -D warnings
python3 scripts/release/source.py dist/Converter-Source.zip
```

Source packaging uses exclusive creation. Select a fresh output name for a second run. It includes the source, public engineering documentation, workflows, issue templates and four project-built test fixtures; it excludes build products, caches, personal payloads, AI handoff prompts and Wine. Regenerate dependency notices and the CycloneDX inventory with Python 3.11+ via scripts/release/inventory.py after cargo fetch --locked in rust. Use Zig 0.14.1 with scripts/test/fixtures.sh to reproduce the project's freestanding test EXEs into build/fixtures. This tool is unnecessary for ordinary builds.

Analysis and tests must not execute imported Windows programs. Keep the pinned runtime validation, code signatures and platform protections intact. Recheck upstream provenance and redistribution terms before changing runtime policy or packaging third-party software.

## Developer CLI

Use cargo run --locked --manifest-path rust/Cargo.toml -p cli -- followed by one command.

| Command | Behavior |
|---|---|
| analyze PATH or validate PATH | Static inspection. A valid PE may have blockers. |
| inspect-runtime PATH | Verify an extracted Wine Devel.app against the compiled inventory. |
| estimate-storage INPUT OUTPUT [--dmg] [--linked or --personal] | Estimate using an existing output directory. |
| diagnostics | Report build host and compiled profile without local paths. |
| build-wrapper REQUEST.json | Build an ad hoc app on the Mac after prerequisite checks. |
| export-dmg REQUEST.json | Build and verify a DMG from the same request. |

scripts/test/wrapper-mac.sh provides a complete example of the request schema with the reviewed EXE hash, trusted launcher template and icon, runtime, output, input and name. Use only your own request files and trusted build resources. Mode defaults to shared. Personal copies require mode personal and personal_rights set to true after a rights check. The CLI has no run command.
