# Local compatibility register · 2026-12-18

**The project owner reports observing VLC.exe running through Wine.** This is a user-reported observation, not an independently reproduced result or a general compatibility claim. No compatibility matrix has been established. The four original Zig 0.14.1 fixtures below were analyzed on Linux and have not been executed as Windows programs on a Mac. Their SHA-256 values are recorded below. A static match with Goblin and the expected subsystem is not guest execution evidence.

| Fixture | Static finding | Mac packaging and execution |
|---|---|---|
| console-x86.exe | PE32, console, WriteFile | Pending |
| windows-x86.exe | PE32, GUI, MessageBoxA | Pending |
| console-x86_64.exe | PE32+, console, WriteFile | Pending |
| windows-x86_64.exe | PE32+, GUI, MessageBoxA | Pending |

```
e76e55179bdafb925f00f6407edae7637ddb2ed9190294f4c8d0af93f35a19b2  tests/fixtures/console-x86.exe
823df5eedc89af3e565a22a39d2096588e019f635399bdcb29e0473be127e045  tests/fixtures/console-x86_64.exe
96cd5ebdcfab61be4d3432179d7475ba9f7d00f8945954d10c64e6f7525ebee5  tests/fixtures/windows-x86.exe
13e8d4c3a0296d106bc43a53c967ace3239f8384a851c02c9d8a0583b2accc5a  tests/fixtures/windows-x86_64.exe
```

Future records must include application name/version/hash, runtime and profile versions, Mac model and OS build, CPU path, backend, options, test date, packaging status, launch evidence, observed functions, failures and known limitations. Treat each release as a new configuration. Use the [physical procedure](docs/MAC_TEST.md).
