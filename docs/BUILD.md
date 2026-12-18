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

Place the **contents** of WindowsToMacConverter at the root of a private repository where you are authorized to build. A push starts both workflows. You can also select **Actions → Apple Silicon development build → Run workflow**. The job requires macos-15 to report arm64. A runner mismatch stops the job. After success, download Converter-arm64-development and mac-build-test-report from that run, then extract the outer artifact ZIP. The separate Engine and security job runs on Ubuntu, including Clippy, RustSec audit and an ARM64 Rust check. Neither workflow installs Wine, executes the EXEs, makes a release public or signs with your Apple identity. The CI environment and the uploaded artifacts require normal GitHub access. This project was initialized locally with no linked remote.

## Signing

Ad hoc signing is the default. It does not establish a trusted origin. To use a Developer ID Application certificate already present in the local keychain, set DEVELOPER_ID to the complete signing identity. To authorize submissions of **the converter only** to Apple, also set NOTARY_PROFILE to an existing notarytool keychain profile. With this option the script submits the signed app archive, checks Accepted, staples, validates, assesses, packages, submits the signed disk image and validates its ticket. Keep credentials in Keychain. Do not include them in files or logs. Verify the real results before distribution. Windows wrappers are always ad hoc and remain local. Runtime signing and nested component entitlements require separate review.

## Portable work

Run scripts/test/check.sh on Linux with rustup, Python 3 and a C compiler. For a type check of the macOS-specific Rust paths, install the aarch64-apple-darwin rust-std target with rustup and use the command below. No Apple linking takes place.

```sh
cargo clippy --manifest-path rust/Cargo.toml --locked --workspace --all-targets --target aarch64-apple-darwin -- -D warnings
python3 scripts/release/source.py dist/Converter-Source.zip
```

Source packaging uses exclusive creation. Select a fresh output name for a second run. Regenerate dependency notices and the CycloneDX inventory with Python 3.11+ via scripts/release/inventory.py after cargo fetch --locked in rust. Use Zig 0.14.1 with scripts/test/fixtures.sh to reproduce the project's freestanding test EXEs into build/fixtures. This tool is unnecessary for ordinary builds.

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
