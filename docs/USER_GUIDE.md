# Using the development app

The following describes the implemented interface, pending a native build and validation.

1. Choose a portable EXE with Command-O or drop it in **New Conversion**. For neighboring DLLs, data or configuration, select the entire folder with exactly one EXE. Review the folder first. Hidden regular files are included. An individual EXE is packaged alone.
2. Inspect architecture, subsystem, imports, delay imports, warnings and blockers. File presence is only an observation. A missing library may be supplied by Wine or may require an authorized publisher package. Never use random DLL sites. Stop if this is an installer, driver, service, managed program with unmet requirements, DRM-dependent title or untrusted software.
3. Choose an existing APFS or HFS+ output folder outside the source and runtime. Review the estimated peak space and first-run working copy. The staging area lives on that output volume. Make additional room for the Wine prefix and logs on your Mac.
4. Choose **Application** to save space, or **Disk image** to create a compressed image containing the app and an Applications link. Each export produces one final item. Existing output names are never replaced.
5. Watch the operation in the footer. Counters include verification reads. Cancellation is cooperative and can be deferred during safe mount and detach. Review **History** for local outcomes. **Export Diagnostics** writes a local summary without EXE contents or input paths.
6. Use **My Applications** to reveal an export or open it. Opening a DMG mounts it. A generated app asks before Wine runs. Decline if you lack confidence in the program. Look for actual application behavior and examine the latest local log. Forget Record removes the reference only.

| Mode | What travels | Requirements |
|---|---|---|
| Shared Wine | Selected Windows files and native launcher | Same exact external Wine location and Rosetta |
| Linked files | Launcher and references | Both original paths, Rosetta and independent backups. Guest execution may change originals. |
| Private copy | Windows files, launcher and an unmodified local runtime copy | Explicit copying rights, Rosetta and a successful relocation test. Keep private. Standalone execution remains unverified. |

Every wrapper has a unique directory under ~/Library/Application Support/Converter/Runs. A new export uses a fresh prefix. Non-linked programs receive a writable working copy there so normal program writes do not change sealed resources. Initial data copying may take time. Changes to the working EXE are rejected. To start over without deleting saves, build under a new name and back up previous data.

This version has no universal compatibility rating, game-specific controls, managed dependency installation, online profile service or installer runner.
