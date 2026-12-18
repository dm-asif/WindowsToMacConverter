# Converter for Apple Silicon

**Development source · 0.1.0 · December 18, 2026.** The portable engine runs and has been tested. The Mac app has not been built, signed, installed or launched. There is no verified installer or sample conversion yet. The end-to-end proof remains open.

Converter is an offline SwiftUI application with a Rust engine and a separate arm64 launcher. It packages a portable Windows program with a Wine launch configuration. The Windows program remains Windows machine code. This version targets one Wine Devel distribution for experiments on macOS 14 through 27 with Rosetta.

## Start here

| Goal | File |
|---|---|
| Check what passed and what remains | [Test report](TEST_REPORT.md) · [Progress](PROGRESS.md) |
| Generate a development installer on Apple Silicon | [Build and CI](docs/BUILD.md) |
| Install and use a future verified build | [Installation](docs/INSTALL.md) · [User guide](docs/USER_GUIDE.md) |
| Test the workflow on an M4 | [Physical test checklist](docs/MAC_TEST.md) |
| Review evidence and limitations | [Research](RESEARCH.md) · [Feasibility](FEASIBILITY.md) · [Compatibility](COMPATIBILITY.md) |
| Inspect engineering decisions | [Architecture](ARCHITECTURE.md) · [Plan](IMPLEMENTATION_PLAN.md) · [Security](SECURITY.md) |
| Check costs and licensing | [Storage and performance](docs/PERFORMANCE.md) · [Runtime](docs/RUNTIME.md) · [Third-party notices](THIRD_PARTY_NOTICES.md) |

## Reproduce a static analysis

Use Rust via rustup and a C compiler on a development host. The first Cargo run fetches the locked development dependencies.

```sh
./scripts/test/check.sh
cargo run --locked --manifest-path rust/Cargo.toml -p cli -- analyze tests/fixtures/windows-x86_64.exe
```

The report should identify a PE32+ x86_64 GUI program importing MessageBoxA and ExitProcess. This command never starts Wine. The four tiny Windows files in tests/fixtures were built for this project from hello.c. No external app, Wine binary, Apple component, developer key or user data is included.

## Build status

The shared Xcode scheme builds the app and invokes the Rust and launcher build. Run `./scripts/release/build-arm64.sh` on an Apple Silicon Mac with the toolchain described in [BUILD.md](docs/BUILD.md), or use the included Apple Silicon workflow in an authorized GitHub repository. There is no public publishing step. No GitHub workflow ran during this source snapshot.
