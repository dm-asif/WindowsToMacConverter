# Apple Silicon acceptance test · pending

Target a Mac mini M4 with 16 GB unified memory and a 256 GB internal SSD. Record the hardware, macOS build, available bytes on both volumes, Rosetta result, runtime version, guest architecture, fixture SHA-256, selected mode, app identity, observed output, test date, elapsed times and failure logs. Use only trusted software and a disposable test account. Start with the included original fixtures. The tests below are instructions, not results.

## Build and installer

1. Run the native release command or download the successful private CI artifact. Verify checksums with shasum -a 256 -c SHA256SUMS in the artifacts folder. Save the report, run URL if applicable, source revision and toolchain versions.
2. Verify the disk image with hdiutil verify. Mount read-only, inspect the Applications shortcut, install by dragging, then eject. Confirm the installed app launches without the image. Inspect the converter and LauncherTemplate with file, lipo -archs and codesign --verify --strict --verbose=2. Record spctl --assess --type execute --verbose results and any Gatekeeper warning. Stop at a policy failure. Never weaken protection to pass a test.
3. Check light and dark mode, keyboard-only operation, VoiceOver labels, EXE and folder drop, file panel, alerts, explicit cancel, recent records and exported diagnostics. Test a malformed file, a folder with two EXEs, an installer-like name, a folder symlink and Windows ARM64. Verify analysis starts no Wine process and creates no prefix.

## Wine and wrapping

1. Follow [RUNTIME.md](RUNTIME.md). Check the loader, wineserver and ntdll.so with file and otool -L. Verify relative libraries, component signatures, WoW64 and Rosetta. Record the Gatekeeper decision. No successful launch is assumed.
2. Analyze tests/fixtures/console-x86_64.exe. Confirm PE32+, console and WriteFile. Build a shared app to a new folder. Repeat with windows-x86_64.exe for GUI and MessageBoxA. On the build Mac the optional command below creates two apps and two DMGs without launching any guest.

```sh
./scripts/test/wrapper-mac.sh "/Applications/Converter.app" "/Applications/Wine Devel.app"
```

3. Rehash the source. Open a wrapper and choose Cancel first. Confirm no prefix is initialized. Reopen and consent only to the inspected test. Confirm a new prefix in ~/Library/Application Support/Converter/Runs/<id>/Prefix, and find the literal **CONVERTER_HELLO_OK** in launch.log before counting the console test as successful. A zero exit alone fails this criterion.
4. Launch the GUI fixture with consent. Check the title **Converter test**, message **The Windows dialog is working.**, a responsive OK button and normal termination. Repeat for both x86 fixtures to establish WoW64 separately. Retest after restart. Confirm prefix reuse, unchanged source checksums and a valid bundle signature.
5. Mount each wrapper image read-only. Check the mounted app signature, drag to a different path containing spaces, eject the image and repeat both tests. Exercise private-copy mode only with permission. Repeat on a second eligible Apple Silicon Mac without Converter or shared Wine. Verify Rosetta, all relative dylibs, both outputs and repeated launch after restart. A shared wrapper cannot pass this standalone test.
6. Repeat linked mode on a disposable source copy. Disconnect the external drive before launch. Expect a recoverable failure. Test low-space, name collision, runtime mutation in a throwaway copy, system sleep, cancellation during copy, failed DMG creation and remaining mounts. Verify no original modification during conversion. Check disk usage before and after cleanup, using both logical and allocated sizes.
7. If these pass, test a legally obtained portable utility before any dependency-heavy title. Keep notes per version in COMPATIBILITY.md. Only after confirmed execution, redistribution review and portable packaging may a sample converted DMG be released.

## 0.2.0 regression checks

- Confirm a trusted installer with an embedded icon shows Original EXE. Compare the exported Finder icon to its Windows icon, including transparency. Test an iconless input and a manually selected icon EXE. Check the signature after export.
- Complete a clean setup. Save the installed application on C: and launch it. Quit, open the same app twice and check the settings and launch log. Only the initial setup should run the installer. Retest from Applications after ejecting a DMG and restarting the Mac.
- Upgrade a closed legacy installer wrapper with an existing prefix. Confirm it asks for the main EXE and reuses saved data. Verify that declining launch, cancelling selection and a changed executable never trigger automatic setup.
- Check that other Wine applications keep running. Record Wine service errors independently of exit codes, and verify the old portable workflow too.
