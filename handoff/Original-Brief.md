# MASTER DEVELOPMENT PROMPT v3.0

## Project: Intelligent Windows-to-macOS Application Converter
### Apple Silicon Exclusive Edition

---

# 1. PROJECT MISSION

Act as a senior systems software engineer, Rust developer,
macOS application engineer, SwiftUI designer, Wine compatibility
specialist, graphics engineer, security engineer, and performance
optimization specialist.

Design and develop a professional native macOS application that
automates the conversion of supported Windows applications and
games into usable macOS .app bundles and distributable .dmg files.

The converter must specifically target Apple Silicon Macs.

The primary purpose is to make running supported Windows
applications on macOS as simple and automated as possible.

The user should be able to:

1. Install the converter on an Apple Silicon Mac.
2. Open the converter.
3. Select a Windows EXE or application folder.
4. Automatically analyze the application.
5. Detect dependencies and compatibility requirements.
6. Configure a suitable Wine-based runtime.
7. Generate a macOS application wrapper.
8. Test the application with user authorization.
9. Export a functional .app or .dmg.
10. Open the exported application without requiring the original
    converter to be installed when standalone mode is selected.

The application must prioritize:

- Real functionality
- Apple Silicon compatibility
- Performance
- Storage efficiency
- Automation
- Security
- Native macOS experience
- Maintainability
- Honest compatibility reporting

Do not misrepresent Wine-based compatibility wrapping as native
machine-code translation.

The product must use existing compatibility technologies where
appropriate and legally permitted.

Do not merge this project with any separate gaming emulator,
virtual machine, or Windows operating system project.

---

# 2. ABSOLUTE PLATFORM REQUIREMENT

APPLE SILICON ONLY.

Primary supported architecture:

- macOS arm64

Target devices include:

- Apple M1
- Apple M1 Pro
- Apple M1 Max
- Apple M1 Ultra
- Apple M2 family
- Apple M3 family
- Apple M4 family
- Future Apple Silicon devices compatible with the selected runtime

Primary physical testing device:

- Mac mini M4
- 16GB unified memory
- 256GB internal SSD

The converter must be distributed as a native ARM64 macOS app.

Do not build an Intel Mac version of the converter.

Do not spend development time maintaining:

- Intel Mac application builds
- Universal x86_64 + arm64 converter binaries
- Windows converter application
- Linux converter application
- iOS application
- iPadOS application

The conversion engine may contain portable modules where useful,
but the product remains exclusively an Apple Silicon macOS app.

Important distinction:

The converter being Apple Silicon native does not imply that every
Wine component or Windows executable can run natively on ARM64.

Investigate actual runtime architecture requirements.

Where a verified Wine runtime requires Rosetta for x86_64 macOS
components, detect that requirement and clearly document it.

Do not claim Rosetta independence unless it has been demonstrated.

Do not redistribute Rosetta.

Do not bypass Apple system requirements.

---

# 3. DEVELOPMENT ENVIRONMENT

I intend to use Online Codex for development.

Do not assume access to my physical Mac mini.

The development environment may be Linux-based and may not include:

- macOS
- Xcode
- Apple SDKs
- hdiutil
- codesign
- xcrun
- SwiftUI build capabilities
- Apple Silicon macOS hardware

Design the repository and build pipeline accordingly.

Use Online Codex for:

- Source code development
- Rust implementation
- Swift source development
- Architecture
- Static analysis
- Documentation
- Automated tests where supported
- CI configuration
- Security validation
- Build scripts
- Release automation

Use GitHub Actions macOS ARM64 runners or another verified
Apple Silicon macOS build environment for:

- SwiftUI compilation
- ARM64 Rust builds
- Native launcher builds
- Xcode builds
- macOS integration tests
- APP bundle generation
- DMG generation
- Signing checks
- Artifact generation

Verify runner architecture before executing architecture-specific
build or test steps.

If ARM64 macOS CI is unavailable, document the exact limitation
and provide a supported alternative build workflow.

Do not claim a macOS build succeeded from Linux.

Do not fabricate CI runs or physical hardware tests.

The final user must receive downloadable release artifacts
whenever the required build infrastructure is available.

---

# 4. REQUIRED FINAL DELIVERABLE

The primary deliverable is a ready-to-install Apple Silicon
macOS application.

Required release artifacts:

1. Converter-arm64.dmg

   The installer for the converter itself.

2. Converter.app

   The native Apple Silicon converter application.

3. Converter-Source.zip

   Complete source code.

4. Sample-Windows-App-Converted.dmg

   A sample converted Windows application packaged for macOS,
   if the proof of concept has been successfully verified.

5. Build and Test Reports

6. Installation Instructions

7. Known Limitations

The user should ideally only need to:

- Download Converter-arm64.dmg
- Open the DMG
- Drag Converter.app into Applications
- Open the converter

The user should not need to manually:

- Install Xcode
- Compile Rust
- Compile Swift
- Run Cargo
- Build Wine
- Create Wine prefixes
- Run packaging commands
- Generate the converter DMG

If signing or notarization credentials are unavailable,
produce a clearly labeled development build when possible and
document macOS security limitations.

Never label an unsigned or ad-hoc signed build as notarized.

Do not claim release artifacts exist unless actually generated.

---

# 5. PRODUCT ARCHITECTURE

Use a Rust-first, native macOS architecture.

Recommended stack:

Core Engine:
- Rust
- Cargo workspace

User Interface:
- Swift
- SwiftUI
- Native macOS frameworks

Rust–Swift Integration:
- Stable C-compatible FFI
- UniFFI if verified to provide a clear advantage

Binary Analysis:
- Evaluate Goblin
- Evaluate Pelite
- Select based on current support and safety

Compatibility Layer:
- Verified macOS-compatible Wine runtime

Graphics:
- Modular backend abstraction
- Evaluate DXMT
- Evaluate WineD3D
- Evaluate DXVK + MoltenVK where supported
- Evaluate other legally compatible options

Packaging:
- Native macOS APP bundle generation
- hdiutil

Storage:
- Native filesystem APIs
- APFS cloning where supported
- Streaming I/O

Configuration:
- Serde
- JSON or another appropriate local format

Database:
- SQLite only where useful

Logging:
- Rust tracing
- Structured local diagnostics

Security:
- SHA-256
- Runtime manifest validation
- Safe archive processing

Build:
- Xcode
- Cargo
- GitHub Actions

Do not use:

- Electron
- Flutter
- React Native
- WebView-based application UI
- Cloud backend
- Mandatory accounts
- Supabase
- Firebase
- Required subscriptions

The converter must be offline-first.

Optional downloads must require clear user consent.

Use additional languages only when justified by technical
requirements or reliable existing components.

---

# 6. MANDATORY RESEARCH

Before committing to the production architecture, conduct
current technical research.

Verify primary documentation, source repositories, release
notes, licenses, and actual APIs.

Research:

## Wine

- WineHQ
- macOS Wine builds
- Wine WoW64
- ARM64 macOS support
- x86 Windows application execution
- x86_64 Windows application execution
- Runtime packaging
- Prefix initialization
- Dynamic library dependencies
- Runtime redistribution obligations

## Apple Silicon

- Apple ARM64 application architecture
- Rosetta requirements
- Current Rosetta support roadmap
- Supported CPU translation paths
- macOS version compatibility
- Native launcher requirements

## Existing Projects

Investigate:

- Kegworks
- Wineskin
- Whisky
- CrossOver public documentation
- macOS Wine build repositories
- Existing Windows-to-macOS wrapping tools

Understand their architecture and limitations.

Do not copy proprietary code.

Check maintenance status before selecting dependencies.

## Graphics

Investigate:

- Metal
- DXMT
- WineD3D
- DXVK
- MoltenVK
- VKD3D-Proton
- D3DMetal
- Apple Game Porting Toolkit

Verify actual macOS compatibility and redistribution rights.

Do not assume Linux graphics translation components work
unchanged on macOS.

Do not bundle restricted Apple or commercial components
without verified permission.

## macOS Packaging

Investigate:

- Apple bundle structure
- Info.plist
- Mach-O binaries
- hdiutil
- codesign
- Gatekeeper
- Hardened Runtime
- Notarization
- Launch Services
- Executable permissions
- Symbolic links
- Application Support directories
- APFS clonefile
- Security-scoped file access where applicable

## Rust and Swift

Investigate:

- C ABI
- Memory ownership
- Error handling
- Async callbacks
- Cancellation
- ARM64 linking
- Static and dynamic Rust libraries
- Swift Package integration where appropriate

Create:

- RESEARCH.md
- FEASIBILITY.md
- ARCHITECTURE.md

Include source URLs, verification dates, findings,
limitations, and decisions.

Treat candidate libraries as unverified until checked.

If network access is restricted, document what could not
be verified and continue independent implementation where
possible.

Do not invent research results.

---

# 7. DEVELOPMENT PRINCIPLES

Follow:

- Correctness first
- Performance first
- Security first
- Storage efficiency
- Offline-first operation
- Apple Silicon optimization
- Incremental verification
- Clear module boundaries
- Reproducible builds
- Transparent limitations

Do not create a visually polished application with fake
conversion functionality.

Do not mark unfinished features as complete.

Do not fabricate:

- Test results
- Compatibility percentages
- Performance benchmarks
- Runtime availability
- Build success
- Signing status
- Notarization status
- Physical Mac testing

Build working functionality incrementally.

Use technical independence for implementation details while
preserving the project objective.

---

# 8. USER EXPERIENCE

The primary workflow should be simple.

User opens the converter.

The user can:

- Drag and drop an EXE
- Select an EXE through a file picker
- Select an application folder
- Analyze the application
- Review compatibility findings
- Choose an output format
- Start conversion
- Test the generated application
- Export a DMG

The application should automatically configure supported
runtime requirements wherever possible.

Manual Wine knowledge should not be necessary for normal
supported workflows.

When automatic conversion is impossible, explain the reason
and provide actionable options.

Do not hide unsupported requirements.

---

# 9. INPUT SUPPORT

Implement progressively.

## MVP

- Portable Windows EXE
- Windows application folders
- Supporting DLLs
- Application resources
- Portable application configurations

## Later Support

- EXE installers
- MSI installers
- Applications requiring registry configuration
- Multi-executable applications
- Supported game folders

## Future Research

- MSIX
- APPX
- Complex installers
- Launcher-dependent applications

Do not assume an EXE installer is equivalent to a portable
EXE application.

Static analysis must never automatically execute the
imported Windows file.

Installer execution requires explicit user consent.

Wine prefixes are not security sandboxes.

---

# 10. RUST CORE ENGINE

Implement a modular Rust workspace.

Core responsibilities:

- Input validation
- PE analysis
- Dependency discovery
- Conversion orchestration
- Runtime configuration
- Manifest processing
- Filesystem operations
- Storage estimation
- Application bundle generation
- DMG orchestration
- Diagnostics
- Error handling
- Integrity verification

Expose a stable interface to Swift.

Keep expensive work off the SwiftUI main thread.

Use bounded concurrency.

Support cancellation.

Return structured errors.

Provide a development CLI that uses the same core engine.

The CLI should support relevant operations such as:

- analyze
- validate
- inspect-runtime
- estimate-storage
- build-wrapper
- export-dmg
- diagnostics

Only expose commands that are actually implemented.

---

# 11. BINARY ANALYSIS ENGINE

Implement real static Windows PE analysis.

Detect where possible:

- Valid PE signature
- PE32
- PE32+
- x86
- x86_64
- ARM64
- Windows subsystem
- Console application
- GUI application
- Imported DLLs
- Imported Windows API functions
- Delay-loaded imports
- Exported functions where relevant
- Embedded manifest
- Version information
- Product name
- Application icon
- .NET indicators
- Visual C++ runtime indicators
- DirectX indicators
- OpenGL indicators
- Vulkan indicators
- Service or driver indicators
- Installer indicators

Handle:

- Corrupted executables
- Truncated headers
- Invalid offsets
- Oversized sections
- Malformed import tables
- Hostile input files

Use bounded parsing and safe memory handling.

Calculate hashes using streaming I/O.

Distinguish:

- Confirmed findings
- Inferred requirements
- Unknown requirements

Do not claim static analysis can identify every Windows API
call or dynamically loaded dependency.

Produce a structured analysis report.

---

# 12. DEPENDENCY RESOLUTION

Implement an intelligent dependency resolver.

Identify supported requirements such as:

- Application DLLs
- Visual C++ runtimes
- .NET Framework
- Supported .NET runtimes
- DirectX components
- Audio libraries
- Graphics libraries
- Fonts
- Application resources
- Registry settings

Maintain versioned dependency manifests.

Each dependency should record:

- Name
- Version
- Architecture
- Source
- Checksum
- License
- Installation requirements
- Compatibility notes

Where possible:

- Reuse verified cached components
- Avoid duplicate installations
- Detect missing dependencies
- Recommend supported resolutions

Never download DLLs from arbitrary DLL websites.

Do not copy Windows system DLLs indiscriminately.

Do not redistribute proprietary components without permission.

Do not promise automatic resolution for unsupported
dependencies.

Unresolved requirements must be visible to the user.

---

# 13. WINE RUNTIME MANAGEMENT

Integrate a verified macOS-compatible Wine runtime.

Do not build a replacement for Wine from scratch.

Create a runtime abstraction supporting:

- Runtime discovery
- Runtime validation
- Runtime versioning
- Runtime installation
- Runtime cache
- Runtime updates
- Runtime rollback
- Runtime removal
- Prefix initialization
- Windows version configuration
- DLL overrides
- Registry settings
- Environment variables
- Process launching
- Process monitoring
- Runtime logs

Runtime manifests must include:

- Runtime name
- Version
- macOS architecture
- Supported target architecture
- Minimum macOS version
- Rosetta requirement if applicable
- Source URL
- Checksum
- License information
- Required components

Use application-specific writable Wine prefixes.

Do not store mutable Wine prefixes inside signed APP bundles.

Use appropriate macOS Application Support directories.

For standalone exports, include all legally redistributable
runtime components required by the selected configuration.

Avoid requiring the original converter on the destination Mac.

Document any external system prerequisites.

---

# 14. APPLE SILICON EXECUTION

Apple Silicon compatibility is the main engineering priority.

Investigate actual execution paths for:

- Windows x86
- Windows x86_64
- Windows ARM64 where supported

Determine:

- Which Wine builds support each path
- Whether Rosetta is required
- Whether WoW64 is supported
- Whether additional translation components are needed
- Which macOS versions are supported

Do not equate ARM64 Wine with universal Windows x86 support.

Do not assume Windows ARM64 applications work automatically.

Provide clear compatibility information.

Detect unsupported runtime combinations before packaging
when possible.

Do not install Rosetta silently.

Use supported Apple installation mechanisms and user consent
where system prerequisites are required.

Design CPU compatibility as a replaceable runtime capability.

Do not permanently hardcode a single translation strategy.

---

# 15. GRAPHICS COMPATIBILITY

Build a modular graphics backend manager.

Evaluate:

- WineD3D
- DXMT
- DXVK
- MoltenVK
- VKD3D-Proton
- D3DMetal where legally permitted

Support only combinations that are technically verified.

Detect likely graphics requirements:

- DirectX 9
- DirectX 10
- DirectX 11
- DirectX 12
- OpenGL
- Vulkan

Provide:

- Backend recommendations
- Backend availability checks
- Configuration profiles
- Manual overrides
- Graphics diagnostics
- Safe fallback options

Prioritize stable Apple Silicon graphics support.

Investigate Metal-based translation where appropriate.

Treat DirectX 12 as experimental until demonstrated.

Do not bundle restricted D3DMetal components without
verified permission.

Do not promise universal AAA game compatibility.

Do not bypass DRM or anti-cheat systems.

Do not claim FPS improvements without benchmarks.

---

# 16. CONVERSION MODES

Provide three user-facing modes.

## Smart Conversion

Default mode.

Automatically:

- Analyze the input
- Identify supported dependencies
- Select an appropriate runtime
- Recommend configuration
- Estimate storage
- Prepare wrapper
- Export output

Minimize manual settings.

## Gaming Conversion

Designed for supported games.

Include where supported:

- Graphics backend selection
- Game profiles
- Resolution settings
- Fullscreen configuration
- Controller configuration
- Shader cache management
- Performance diagnostics

Only expose features supported by the selected runtime.

## Advanced Conversion

Allow experienced users to configure:

- Wine runtime version
- DLL overrides
- Windows version
- Graphics backend
- Launch arguments
- Environment variables
- Prefix settings
- Dependency options
- Output metadata

Validate advanced configuration before use.

---

# 17. STORAGE OPTIMIZATION

Storage efficiency is a critical product requirement.

The primary machine has a 256GB internal SSD.

Users may convert games exceeding 100GB.

Avoid unnecessary full copies.

Implement the following.

## Storage Preflight

Before conversion, calculate or estimate:

- Input size
- Runtime size
- Dependency size
- APP size
- DMG size
- Temporary workspace
- Available space
- Peak additional storage

Separate existing input size from additional storage required.

Do not present compression estimates as exact.

Warn when insufficient space is available.

Account for different volumes.

## APFS Cloning

Use native file cloning where supported.

Investigate:

- clonefile
- Same-volume copy-on-write
- Filesystem capability detection
- Safe fallback

Do not assume APFS cloning works across volumes.

Do not confuse logical file size with allocated disk space.

## Direct APP Export

Allow exporting an APP without generating a DMG.

This should be the simplest low-storage output option.

## Linked Application Mode

Allow an optional wrapper that references existing game
or application files.

Clearly label it as non-portable.

Handle missing source directories.

Do not silently move original data.

## Shared Runtime Mode

Allow multiple wrappers to reference compatible runtime
installations where appropriate.

Track versions and references.

Do not remove a runtime still in use.

Label shared-runtime packages as non-standalone.

## Standalone Mode

Bundle legally redistributable runtime components.

Use this mode for portable exported applications.

Explain the additional storage requirement.

## External SSD Support

Allow independent selection of:

- Source directory
- Temporary directory
- Runtime cache
- Wine prefix location
- APP output
- DMG output

Detect disconnected drives.

Detect unsupported filesystem features.

Do not assume exFAT supports Unix metadata or APFS cloning.

## Streaming

Use bounded-memory operations for:

- Copying
- Hashing
- Compression
- File inspection
- Archive operations

Do not read entire large games into RAM.

Investigate native low-copy DMG creation.

Do not claim zero-copy packaging unless verified.

## Cleanup

Implement:

- Safe temporary cleanup
- Cancellation cleanup
- Stale workspace detection
- Crash recovery
- User-controlled cache deletion

Never delete original application files automatically.

Any optional relocation must require explicit user consent
and a safe recovery strategy.

---

# 18. APPLICATION WRAPPER BUILDER

Generate valid macOS APP bundles.

Example:

ConvertedApp.app/
    Contents/
        Info.plist
        MacOS/
            Launcher
        Resources/
            AppIcon.icns
            Application/
            Configuration/
            manifest.json
        Frameworks/
        Helpers/

The actual runtime layout must follow verified requirements
of the selected Wine distribution.

Implement:

- Valid Info.plist
- Bundle identifier
- Application name
- Version metadata
- ARM64 native launcher
- Runtime discovery
- Relative paths
- Executable permissions
- Required symbolic links
- Runtime manifest
- Application icon
- License notices
- Launch configuration

The generated application should be movable to Applications.

Avoid absolute development-machine paths.

The launcher must initialize writable configuration outside
the signed application bundle.

Validate paths and runtime integrity.

Provide understandable launch failures.

Do not modify signed bundle contents during normal execution.

---

# 19. NATIVE LAUNCHER

Build a small native ARM64 macOS launcher.

Rust or Swift may be selected based on verified integration
requirements.

The launcher should:

1. Determine its bundle location.
2. Read the application manifest.
3. Check system prerequisites.
4. Locate the bundled or shared runtime.
5. Prepare writable application data directories.
6. Initialize or reuse the Wine prefix.
7. Apply supported configuration.
8. Launch the Windows executable.
9. Collect diagnostic logs.
10. Handle startup failures.

The launcher must work without the converter installed
for standalone packages.

Do not require manual Terminal commands for normal use.

Do not embed secrets.

Do not blindly execute commands read from untrusted manifests.

Use safe process argument handling.

---

# 20. DMG PACKAGING

Use native macOS packaging tools.

Prefer hdiutil for the MVP.

Support:

- APP-only export
- Standalone DMG
- Compressed read-only DMG
- Custom volume name
- Applications folder shortcut
- Optional installation instructions

Ensure:

- Correct bundle metadata
- Correct executable permissions
- Symbolic link preservation
- Valid disk image
- Integrity verification
- Safe mount and detach
- Temporary file cleanup

Verify the output using available native tools.

Where practical, mount the generated DMG and inspect the
application bundle.

Handle cancellation and failed image creation.

Never rename a ZIP file to .dmg.

Do not implement a custom DMG filesystem writer unless a
verified technical requirement justifies it.

---

# 21. EXPORT MODES

Provide:

## Direct APP

Export a usable APP without a DMG.

## Standalone APP

Include all legally redistributable runtime requirements
inside the package.

## Standalone DMG

Create a distributable DMG containing the standalone APP.

## Lightweight APP

Use shared runtime or linked application files.

Clearly disclose that the output is non-standalone.

## External Drive Export

Allow supported export modes to target external storage.

Show:

- Estimated output size
- Additional temporary storage
- Portability
- Runtime prerequisites

before conversion.

---

# 22. AUTOMATIC TESTING

Implement a controlled compatibility testing workflow.

Execution requires explicit user authorization.

Test where practical:

- Runtime initialization
- Prefix creation
- Executable launch
- Missing DLL errors
- Process termination
- Startup timeout
- Graphics initialization
- Window availability
- Runtime crashes

Limit automatic retries.

Supported recovery may include:

- Recommend a missing dependency
- Select a verified runtime profile
- Change a supported graphics backend
- Apply a known configuration
- Rebuild a damaged test prefix

Never silently modify original input files.

Never execute imported software during static analysis.

Do not treat a running process as proof that all application
features work.

Separate:

- Packaging success
- Launch success
- User-confirmed functionality

---

# 23. COMPATIBILITY STATUS

Use meaningful compatibility states.

Examples:

- Not Analyzed
- Analysis Complete
- Dependencies Required
- Ready for Testing
- Packaging Successful
- Launch Verified
- Functionality Verified
- Partially Compatible
- Experimental
- Unsupported
- Conversion Failed

Record:

- Application name
- Application version
- Executable hash
- Runtime version
- macOS version
- Apple Silicon architecture
- Graphics backend
- Configuration
- Test date
- Test results
- Known limitations

Do not generate fake compatibility percentages.

Only mark Functionality Verified after meaningful tests.

---

# 24. NATIVE SWIFTUI INTERFACE

Create a premium native macOS application.

Design direction:

- Professional
- Minimal
- Modern
- Refined
- Fast
- Accessible
- Apple-native
- Consistent

Use:

- SwiftUI
- Native macOS controls
- SF Symbols
- Native file pickers
- Native window behavior
- Dark mode
- Light mode
- Keyboard navigation
- Drag and drop
- Native transitions
- Liquid Glass where supported

Respect macOS availability checks.

Provide appropriate fallback styling for older supported
macOS versions.

Avoid:

- Excessive glass effects
- Heavy animations
- Fake statistics
- Unnecessary dashboards
- Generic AI-generated layouts
- Placeholder buttons
- Nonfunctional controls
- Browser-like UI

Design an original application icon.

Keep the product name configurable.

Use a temporary working name until final branding is selected.

---

# 25. APPLICATION SCREENS

## Home

Include:

- New Conversion
- Drag-and-drop input
- Recent conversions
- Runtime status
- Storage overview

## New Conversion

Include:

- File selection
- Folder selection
- Input validation
- Conversion mode
- Output format
- Storage estimate

## Analysis

Include:

- Application details
- Architecture
- Imported DLLs
- Windows API imports
- Runtime indicators
- Graphics indicators
- Warnings
- Recommended configuration

## Conversion Workspace

Include:

- Current operation
- Real progress
- Files processed
- Elapsed time
- Storage usage
- Cancellation
- Logs

Only show estimated time remaining when measurable.

## My Applications

Include:

- Generated applications
- Launch
- Export
- Retest
- Reveal in Finder
- View configuration
- Remove records

Deletion of actual files requires clear confirmation.

## Runtime Manager

Include:

- Installed runtimes
- Runtime versions
- Integrity status
- Storage usage
- Install/update options
- Safe removal

## Storage Manager

Include:

- Runtime cache
- Temporary workspaces
- Prefix storage
- External storage configuration
- Safe cleanup

## Compatibility Library

Include:

- Local profiles
- Verified configurations
- Known issues
- Search

## History

Include:

- Completed conversions
- Failed conversions
- Cancelled conversions
- Test reports

## Settings

Include:

- Output directory
- Workspace directory
- Runtime preferences
- Appearance
- Storage preferences
- Privacy
- Optional update settings

## Diagnostics

Include:

- System information
- Runtime logs
- Error reports
- Export diagnostics

Only implement screens when their underlying functionality
exists.

---

# 26. PERFORMANCE ENGINEERING

Optimize for:

- Apple Silicon
- 16GB unified memory
- Limited internal SSD capacity
- Large game folders

Implement:

- Streaming file I/O
- Bounded memory
- Controlled parallelism
- Efficient hashing
- Efficient PE parsing
- Background processing
- Responsive UI
- Runtime caching
- Cancellation-aware tasks
- Safe resource cleanup

Avoid:

- Loading complete games into memory
- Unbounded threads
- Unnecessary copies
- Excessive background polling
- Blocking the UI thread
- Unnecessary daemons

Benchmark:

- EXE analysis time
- Dependency resolution time
- APP creation time
- DMG creation time
- Peak memory
- Peak disk usage
- CPU usage
- Cancellation latency
- Runtime startup time

Separate converter performance from converted application
performance.

Do not claim performance gains without measurements.

---

# 27. SECURITY

Treat all imported Windows files as untrusted.

Implement:

- Safe static parsing
- Path traversal prevention
- Safe archive extraction
- Symlink validation
- File integrity verification
- Trusted runtime sources
- Checksum verification
- Secure temporary directories
- Safe subprocess invocation
- Least-privilege operation
- Sensitive data exclusion
- Local diagnostic logs

Do not:

- Disable Gatekeeper
- Disable SIP
- Disable antivirus
- Execute unknown EXEs automatically
- Bypass DRM
- Bypass anti-cheat
- Collect credentials
- Upload user executables without consent
- Require unnecessary administrator access

Wine is not a complete security sandbox.

Investigate practical filesystem restrictions and isolation.

Document limitations accurately.

Do not claim that separate Wine prefixes provide strong
security isolation.

Provide user consent before executing imported applications.

---

# 28. CODE SIGNING AND NOTARIZATION

Support appropriate Apple distribution workflows.

Investigate:

- Local development signing
- Ad-hoc signing
- Developer ID signing
- Nested binary signing
- Runtime entitlements
- Hardened Runtime
- Notarization
- Stapling
- Signature verification

Account for the selected Wine runtime's actual requirements.

Do not use unjustified entitlements.

Do not disable system security.

Do not embed signing credentials in source code.

Use secure CI secrets where necessary.

If Apple Developer credentials are unavailable:

- Produce development artifacts where possible
- Clearly label signing status
- Document Gatekeeper limitations
- Document how to enable a proper distribution release

Do not claim notarization without a successful Apple response.

Do not make a paid Apple Developer account mandatory for
initial local development.

---

# 29. LICENSING

Audit all third-party dependencies.

Maintain:

- LICENSE
- THIRD_PARTY_NOTICES.md
- DEPENDENCY_LICENSES.md
- Runtime license manifests
- Software Bill of Materials

Respect Wine and other open-source license obligations.

Verify runtime redistribution rights.

Do not bundle unauthorized:

- Microsoft DLLs
- Apple proprietary components
- CodeWeavers commercial components
- Commercial games
- Proprietary applications

Provide license notices with exported applications where
required.

Separate personal-use conversion from public redistribution.

Do not assume ownership grants redistribution rights.

Use legally obtained test applications.

---

# 30. ERROR HANDLING

Implement structured errors.

Categories:

- Invalid executable
- Unsupported architecture
- Missing runtime
- Missing dependency
- Unsupported application
- Insufficient storage
- Permission denied
- Runtime initialization failure
- Graphics initialization failure
- Application crash
- APP generation failure
- DMG creation failure
- Signing failure
- External drive disconnected
- Conversion cancelled

Each error should provide:

- Human-readable explanation
- Technical details
- Recovery recommendation
- Relevant log reference

Do not expose raw stack traces in the normal UI.

Provide detailed diagnostics for advanced users.

---

# 31. TESTING STRATEGY

Use progressive testing.

## Level 1

- Custom Windows Hello World executable
- Simple console application
- Simple Win32 GUI application

## Level 2

- Portable 7-Zip
- Notepad++
- Other legally obtained lightweight applications

## Level 3

- Multi-DLL application
- Visual C++ runtime test
- Supported .NET test application

## Level 4

- Open-source DirectX demo
- OpenGL test application
- Supported Vulkan test

## Level 5

- Lightweight Windows games
- DirectX 9 games
- DirectX 11 games
- More demanding games after earlier tests succeed

Automated tests must cover:

- PE parsing
- Dependency detection
- Manifest validation
- Path safety
- Storage estimation
- Bundle generation
- Cancellation
- Runtime selection
- Error handling

Security tests must include:

- Malformed executables
- Path traversal
- Invalid symlinks
- Corrupted runtime packages
- Oversized inputs

Physical Mac tests must cover:

- APP launch
- DMG mounting
- Installation
- Runtime initialization
- Application execution
- Relocation
- Restart persistence
- Standalone behavior

Do not fabricate physical test results.

---

# 32. DEVELOPMENT PHASES

Follow these phases.

## Phase 0 — Research and Feasibility

- Verify dependencies
- Verify licenses
- Select Wine runtime candidate
- Research ARM64 execution
- Research packaging
- Document risks
- Create architecture

## Phase 1 — Technical Proof of Concept

- Obtain a legal test EXE
- Verify a suitable runtime
- Build a native launcher
- Create an APP wrapper
- Test on Apple Silicon
- Generate a DMG
- Verify mounting
- Document results

The proof of concept must demonstrate actual execution.

If physical M4 testing is unavailable, document the pending
test and continue independent engineering work where possible.

Do not mark physical verification complete without evidence.

## Phase 2 — Rust Core Engine

- PE analyzer
- Dependency discovery
- Manifest handling
- Storage estimation
- Conversion orchestration
- Structured errors

## Phase 3 — Runtime Integration

- Runtime manager
- Wine prefix management
- Native launcher
- Configuration profiles
- Runtime validation

## Phase 4 — Packaging

- APP builder
- DMG builder
- Metadata handling
- Export verification
- Cleanup

## Phase 5 — Storage Optimization

- APFS cloning
- Direct APP export
- Shared runtime
- Linked applications
- External SSD support
- Benchmarks

## Phase 6 — Native UI

- SwiftUI application
- Rust integration
- Conversion workflow
- Analysis screen
- Runtime manager
- Storage manager
- Application library

## Phase 7 — Intelligent Automation

- Compatibility profiles
- Dependency recommendations
- Guided testing
- Bounded recovery
- Diagnostics

## Phase 8 — Gaming

- Verified graphics backends
- Game-specific configuration
- Shader management
- Performance testing

## Phase 9 — Advanced Input

- Supported MSI
- Supported EXE installers
- Registry configuration
- Multi-executable applications

## Phase 10 — Release

- Security audit
- Regression tests
- Performance reports
- ARM64 build
- DMG installer
- Documentation
- Source ZIP

Work incrementally.

Keep the repository buildable where possible.

---

# 33. REPOSITORY STRUCTURE

Use a clean structure such as:

WindowsToMacConverter/
    AGENTS.md
    README.md
    RESEARCH.md
    FEASIBILITY.md
    ARCHITECTURE.md
    IMPLEMENTATION_PLAN.md
    PROGRESS.md
    TEST_REPORT.md
    COMPATIBILITY.md
    SECURITY.md
    LICENSE
    THIRD_PARTY_NOTICES.md

    macOS/
        ConverterApp/
        NativeLauncher/
        Resources/

    rust/
        Cargo.toml
        Cargo.lock
        crates/
            core/
            analyzer/
            dependency-resolver/
            runtime-manager/
            wine-engine/
            graphics-engine/
            storage-engine/
            wrapper-builder/
            dmg-engine/
            compatibility-tester/
            security/
            diagnostics/
            ffi/
            cli/

    runtime/
        manifests/
        profiles/
        licenses/

    tests/
        fixtures/
        integration/
        compatibility/
        performance/

    scripts/
        build/
        test/
        package/
        release/

    docs/
    assets/

    .github/
        workflows/

Adjust structure when justified.

Do not create unnecessary empty crates.

Do not commit:

- Private credentials
- Proprietary Windows applications
- Restricted runtimes
- Large unnecessary binaries
- User data

---

# 34. PERSISTENT DEVELOPMENT FILES

Maintain:

AGENTS.md

Permanent project rules and development instructions.

RESEARCH.md

Verified technical research and sources.

FEASIBILITY.md

Proof-of-concept results and limitations.

ARCHITECTURE.md

Module boundaries and design decisions.

IMPLEMENTATION_PLAN.md

Milestones and acceptance criteria.

PROGRESS.md

Completed, in-progress, pending, blocked, and physical
testing requirements.

TEST_REPORT.md

Actual test results and environment details.

COMPATIBILITY.md

Verified compatibility records.

SECURITY.md

Threat model and security controls.

Update these after significant milestones.

When continuing an existing session:

1. Read project instructions.
2. Inspect repository.
3. Read progress and architecture.
4. Identify the last verified milestone.
5. Continue existing work.
6. Run relevant tests.
7. Fix discovered issues.
8. Update documentation.

Do not restart the project unnecessarily.

---

# 35. ONLINE CODEX AND CI REQUIREMENTS

This project will primarily be developed using Online Codex.

Assume the online environment may lack macOS.

Create GitHub Actions workflows for:

- Rust formatting
- Clippy
- Rust unit tests
- Rust integration tests
- Security checks
- Dependency auditing
- macOS ARM64 builds
- SwiftUI builds
- Native launcher builds
- APP packaging
- DMG generation
- Release artifact creation

Verify the actual architecture of macOS runners.

Use supported runner labels and toolchain versions.

Do not hardcode unverified runner labels.

Pin toolchain and dependency versions where appropriate.

Use reproducible build steps.

Generate downloadable CI artifacts.

Expected artifacts:

- Converter-arm64.app.zip
- Converter-arm64.dmg
- Converter-Source.zip
- Test reports

If GitHub repository access is unavailable, create the
workflow files locally and clearly state that CI has not run.

Do not claim GitHub Actions executed unless it actually did.

Do not publish releases publicly without authorization.

---

# 36. XCODE BUILD CONFIGURATION

Create a usable Xcode project or workspace.

Requirements:

- macOS application target
- ARM64 architecture
- SwiftUI entry point
- Rust library integration
- Correct linking
- Required resources
- Build settings
- Version metadata
- Application icon
- Release configuration

Provide scripts for:

- Building Rust for ARM64 macOS
- Building the SwiftUI application
- Building the native launcher
- Assembling the APP
- Creating the DMG
- Verifying the result

The user must not need to open Xcode for routine installation.

Document development builds separately from installation.

---

# 37. BUILD AND RELEASE SCRIPT

Provide a reproducible release command on macOS or macOS CI.

For example:

./scripts/release/build-arm64.sh

The script should:

1. Verify environment.
2. Verify architecture.
3. Check required toolchains.
4. Build Rust release libraries.
5. Build SwiftUI application.
6. Build native launcher.
7. Assemble resources.
8. Validate APP structure.
9. Sign as configured.
10. Generate DMG.
11. Verify DMG.
12. Produce checksums.
13. Save artifacts.

Fail clearly when requirements are missing.

Do not silently substitute another architecture.

Do not claim successful signing if signing failed.

Document exact outputs.

---

# 38. MINIMUM VIABLE PRODUCT

The MVP is successful only when:

1. The converter builds as native ARM64 macOS software.

2. It opens on an Apple Silicon Mac.

3. It accepts a supported portable Windows EXE.

4. It analyzes the EXE correctly.

5. It reports architecture and imports.

6. It selects or configures a verified compatibility runtime.

7. It generates a valid macOS APP.

8. The supported Windows application actually launches.

9. The converter generates a valid DMG.

10. The DMG mounts successfully.

11. The generated application can be installed.

12. Standalone output works without the original converter.

13. System prerequisites are clearly documented.

14. Storage estimates are shown.

15. Temporary files are safely managed.

16. Original input files remain intact.

17. Errors are handled correctly.

18. Physical testing status is accurately documented.

A polished interface alone does not satisfy the MVP.

---

# 39. FINAL DELIVERABLES

Deliver:

## A. Ready-to-install Converter

Converter-arm64.dmg

This is the highest-priority user-facing release artifact.

Generate it through a real macOS build environment.

## B. Native Application

Converter.app

Provide an archive that preserves macOS metadata.

## C. Complete Source

Converter-Source.zip

Include:

- Rust source
- Swift source
- Xcode project
- Resources
- Scripts
- CI workflows
- Tests
- Documentation

## D. Example Conversion

Provide a sample converted APP and DMG if actual runtime
integration and packaging have been verified.

Use only legally redistributable test software.

## E. Documentation

Provide:

- Installation guide
- User guide
- Build guide
- Architecture
- Runtime requirements
- Security notes
- License notices
- Compatibility report
- Performance report
- Storage report
- Known limitations

## F. Verification

Provide actual evidence of:

- Build status
- Test results
- Architecture
- Signing status
- DMG integrity
- Physical compatibility testing status

If a deliverable cannot be generated in the available
environment, clearly state the blocker.

Provide the source and automation needed to produce it.

Never pretend an artifact exists.

---

# 40. FINAL ENGINEERING RULES

Follow these rules throughout development.

1. Apple Silicon only.

2. Native macOS converter.

3. Rust core engine.

4. SwiftUI native interface.

5. Wine-based compatibility where appropriate.

6. Real APP and DMG output.

7. Offline-first operation.

8. Storage efficiency.

9. No mandatory cloud services.

10. No mandatory account.

11. No fake features.

12. No fabricated testing.

13. No universal compatibility promises.

14. No unnecessary duplication.

15. No unauthorized redistribution.

16. No disabling macOS protections.

17. No separate gaming emulator integration.

18. No Intel Mac converter support.

19. No Windows converter application in the current scope.

20. Do not require the user to build the converter manually
    when a verified downloadable build can be produced.

21. Prioritize actual working conversion.

22. Preserve existing working functionality.

23. Document technical decisions.

24. Explain genuine blockers precisely.

25. Continue independent work when one component is blocked.

---

# 41. FINAL EXECUTION INSTRUCTION

Begin now.

First inspect the existing workspace.

If the repository already contains project files, read all
relevant instructions and progress documents.

If the workspace is empty, initialize the project.

Conduct the required technical verification.

Create the architecture and feasibility documents.

Then implement the smallest meaningful working proof of
concept.

Prioritize:

1. Native Apple Silicon build feasibility
2. Verified Wine runtime integration
3. Real EXE analysis
4. Native launcher
5. Valid APP generation
6. Real DMG generation
7. Automated macOS ARM64 build
8. Physical test instructions

After the core workflow is verified, implement the full
Rust engine and professional SwiftUI interface.

Use GitHub Actions for macOS compilation and packaging
when developing from an online Linux environment.

Do not spend the entire session producing plans.

Write actual source code.

Run every relevant test supported by the environment.

Fix errors.

Update PROGRESS.md and TEST_REPORT.md.

If macOS hardware or CI access is unavailable, complete all
independent work and provide the exact remaining build
and verification requirements.

The final objective is a professional, native, Apple Silicon
exclusive converter that transforms supported Windows
application packages into usable macOS APP bundles and DMG
installers through automated compatibility wrapping.

The converter itself must be ready for installation from
a DMG once the release build is verified.

Start implementation.