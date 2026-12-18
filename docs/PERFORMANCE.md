# Storage and performance · 2026-12-18

## Measured on Linux x86_64

Release-mode converter-dev, Rust 1.94.0, local overlay filesystem. Python timed whole CLI invocations including process launch and JSON parsing. One small test file and one specific runtime were used. OS caching was uncontrolled. Reproduce with tests/performance/bench.py followed by the path to the release CLI and optional path to Wine Devel.app.

| Operation | Input | Runs | Median | Range |
|---|---|---:|---:|---:|
| Static PE inspection, dependency hints and SHA-256 | windows-x86_64.exe, 3,072 bytes | 20 | 1.63 ms | 1.16–3.47 ms |
| Full extracted Wine content verification | 1,030,448,596 bytes, 6,198 entries | 3 | 1,229.71 ms | 1,016.31–1,523.82 ms |

Measured maximum child RSS was 11,392 KiB. Cumulative child CPU across those 23 calls was 2.716 s user and 1.048 s system. No Apple Silicon data, games, app or DMG creation timings, runtime startup, cancellation latency, physical disk peak or standalone speed were measured. The synthetic 100 GiB estimate test does not copy 100 GiB.

## Storage model

Existing input and shared runtime are separate from additional output space. The estimated app comprises copied payload, optional private runtime, 16 MiB allowance and 4 KiB per input entry. Linked mode excludes payload bytes from the app. There are no dependency downloads. DMG budgeting adds 120% of the app estimate plus 128 MiB for the image, and another app estimate plus 128 MiB of working space. Every mode includes a further 32 MiB reserve. These are planning allowances, not compressed sizes, limits or measured peaks.

Staging and publication use one selected output volume, conservatively restricted to APFS or HFS+ on macOS. A direct app avoids image staging. clonefile is attempted per file with streaming fallback. No space savings are credited before copying. Actual allocation depends on compression, metadata, free blocks, snapshots and clone support. The system may consume more scratch space.

On first launch copied payloads need up to another payload's logical size for writable working files in Application Support, plus a variable prefix, caches and logs. The UI separates that estimate from the conversion peak. A clone across volumes can fall back to a full copy. There is no automatic prefix relocation, capacity guarantee or cache purge. Linked mode avoids this copy but can expose originals to application writes. Use a backed-up duplicate. Use an APFS external SSD if internal capacity is limited.
