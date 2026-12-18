# Runtime prerequisites

The only candidate in this build is [Gcenx Wine Devel 11.23](https://github.com/Gcenx/macOS_Wine_builds/releases/tag/11.23), asset wine-devel-11.23-macos-x64.tar.xz. Wine is supplied separately. Keep the original distribution intact. These steps are for a trusted test environment with the rights to use and, if needed, copy the software.

1. Review the source, release notes and licenses. If authorized, obtain the specific asset directly from its publisher. Verify SHA-256 before opening it. The expected value is `65b8b5c9a3efce2c9048e3f1210d2e16800266fd641b4ed608a74332fad23a40`. The optional Python 3.11 script scripts/test/verify-archive.py reads the pinned archive without extraction.
2. Use a trusted Mac extraction tool that preserves permissions and relative links. Keep the app unmodified, normally at /Applications/Wine Devel.app. Allow macOS to perform its normal checks. If system policy rejects it, stop. No workaround is provided. The converter accepts an extracted directory, never an arbitrary archive.
3. Use the system-supported Rosetta setup if offered by Apple and you consent. Converter checks the x86_64 execution path with /usr/bin/arch and /usr/bin/true. This can prompt for a prerequisite. It does not run an installer.
4. In **Wine Runtime**, choose the app and verify it. The checker compares 6,198 entries, including 400 links, and 1,030,448,596 logical file bytes. A version change, additional files or different link targets can invalidate it. Keep each exact shared version until all dependent wrappers are retired. There is no automated update or removal.

The candidate can only be evaluated on macOS 14 through 27 under this profile. Apple describes general Rosetta support through macOS 27. No guarantee applies to newer macOS versions. The combined runtime has not been approved for redistribution. See [the license review](../runtime/licenses/README.md).
