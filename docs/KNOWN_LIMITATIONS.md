# Known limitations

Version 0.2.0 has a successful Apple Silicon development build and CI checks; the downloaded artifact is ad hoc signed and not notarized. The project owner reports observing VLC.exe running through Wine, but this is not independently reproduced and does not establish general compatibility. The included test fixtures have not been executed on a Mac.

See [PROGRESS.md](../PROGRESS.md) for current status, [SECURITY.md](../SECURITY.md) for trust boundaries, and [TEST_REPORT.md](../TEST_REPORT.md) for evidence and outstanding acceptance checks. GUI behavior across apps, Gatekeeper acceptance, relocation, private-copy portability and standalone operation remain unverified. This is experimental software, not production-ready or universally compatible.
