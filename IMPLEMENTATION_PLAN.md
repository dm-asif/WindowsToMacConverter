# Milestones and acceptance

The next gate is a real Apple Silicon build. Portable work can proceed in parallel only when it does not claim passing a later gate.

| Phase | Acceptance criterion | State |
|---|---|---|
| 0 · Research | Check upstream APIs, runtime bytes, host architecture and legal risks | Static evidence captured. Full runtime distribution review pending. |
| 1 · Proof | Observe the console marker, interact with Win32 UI, relocate an app, verify and install from a mounted image | Blocked on Apple Silicon execution |
| 2 · Engine | Validate PE headers, import details and bounded filesystem behavior with differential and adversarial tests | Portable subset tested. Rich resource metadata and recursive dependency resolution pending. |
| 3 · Wine | Pin and validate a real runtime, initialize and reuse prefixes, detect Rosetta failures and confirm both guest architectures | Integrity tested. Mac process checks pending. |
| 4 · Packaging | Verify signed app, mounted image and relocation on macOS | Implemented in source, unverified on target |
| 5 · Storage | Verify APFS clones and fallback, working copies, linked originals, removable volumes and cancellation under load | Logical model and stream tests passed. Native storage and recovery tests pending. |
| 6 · Interface | Build in Xcode, test keyboard, accessibility, responsive cancellation, import and export | Syntax checked. Native build and user testing pending. |
| 7 · Automation | Versioned dependency recipes, per-release known issues, diagnostic classification, guided safe retests | Basic hints and manual launch only |
| 8 · Games | Demonstrate a legally usable backend and measure it on hardware before adding controls | Research only |
| 9 · Installers | Require explicit consent, bounded installer state and verified entry discovery | Deferred |
| 10 · Release | Complete security, legal and physical checks. Verify release signatures, notarization, artifacts and installation | Blocked |

After the proof, prioritize failures observed on the target. Validate shared and private copies independently. Only classify an application as functional when a meaningful task passes and the result is recorded. The sample DMG depends on both demonstrated execution and redistribution clearance.
