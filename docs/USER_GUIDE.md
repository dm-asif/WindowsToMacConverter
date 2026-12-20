# Using the development app

## Install once and reopen

1. For an app that repeatedly opens setup, quit it, choose **Upgrade Existing Installer App…** and select the old generated .app. An old DMG can be mounted to select the .app inside. Keep the old files until you have tested the new app. The upgrade reads its signed manifest and packages the same installer under a new app name. It reuses the same Wine folder on this Mac. For a fresh install, open the Windows setup EXE and select **Install once**. Installer hints are based on filenames. Check the mode yourself for other installers.
2. Pick a short name and use **Create Application**. Keep that .app in Applications. If you created a DMG instead, drag the generated .app to Applications and eject the DMG. **My Applications** can open a matching copy in Applications with the original name and bundle ID.
3. Open the new .app. If the Wine folder already has the program, select its EXE. Otherwise click **Run Installer**, complete setup to the default C: location, uncheck any option to launch immediately and finish. When a setup process hands off to a child, wait for it to finish. Use **Later** to come back after setup.
4. Save the main program, for example `Program Files (x86)/VideoLAN/VLC/vlc.exe`. Use **Browse…** for custom locations on this Wine drive. Review the path and confirm **Run with Wine**. On later launches, open the very same .app and confirm. There is no need to reconvert it. Creating a fresh export starts a separate Wine folder.
5. If the EXE changes or disappears, select the trusted main program again. Use **Change EXE…** to switch targets. If installation actually failed, reopen the .app and choose **Retry Setup…** only when needed. Failed setup can leave partial files. Back up the prefix before changes. Copying the wrapper to another user or Mac does not transfer the installation.

### App icon

Export reads the first Windows icon group and uses its highest usable resolution. If setup uses a different logo, **Choose Icon EXE…** lets you select the actual program file for its icon before export. An imported EXE without a decodable icon gets the default icon. The icon is written before signing. Re-export or upgrade to change an existing bundle. Wine's own process icon can still appear in the Dock.

## Conversion basics

1. Choose an installer or portable EXE with Command-O or drop it in **New Conversion**. For neighboring DLLs, data or configuration, select the entire folder with exactly one EXE. Review the folder first. Hidden regular files are included. An individual EXE is packaged alone.
2. Inspect architecture, subsystem, imports, delay imports, warnings and blockers. File presence is only an observation. A missing library may be supplied by Wine or may require an authorized publisher package. Never use random DLL sites. Stop if this is an MSI package, driver, service, managed program with unmet requirements, DRM-dependent title or untrusted software.
3. Choose an existing APFS or HFS+ output folder outside the source and runtime. Review the estimated peak space and first-run working copy. The staging area lives on that output volume. Make additional room for the Wine prefix and logs on your Mac.
4. Choose **Application** to save space, or **Disk image** to create a compressed image containing the app and an Applications link. Each export produces one final item. Existing output names are never replaced.
5. Watch the operation in the footer. Counters include verification reads. Cancellation is cooperative and can be deferred during safe mount and detach. Review **History** for local outcomes. **Export Diagnostics** writes a local summary without EXE contents or input paths.
6. Use **My Applications** to reveal an export or open it. Opening a DMG mounts it. A generated app asks before Wine runs. Decline if you lack confidence in the program. Look for actual application behavior and examine the latest local log. Forget Record removes the reference only.

| Mode | What travels | Requirements |
|---|---|---|
| Shared Wine | Selected Windows files and native launcher | Same exact external Wine location and Rosetta |
| Linked files | Launcher and references | Both original paths, Rosetta and independent backups. Guest execution may change originals. |
| Private copy | Windows files, launcher and an unmodified local runtime copy | Explicit copying rights, Rosetta and a successful relocation test. Keep private. Standalone execution remains unverified. |

Each fresh wrapper gets its own directory under ~/Library/Application Support/Converter/Runs. A new export uses a fresh prefix. Non-linked programs receive a writable working copy there so normal program writes do not change sealed resources. Initial data copying may take time. Changes to the working EXE are rejected. To start over without deleting saves, build under a new name and back up previous data.

This version has no universal compatibility rating, game-specific controls, managed dependency installation, online profile service, MSI support or Windows service management.
