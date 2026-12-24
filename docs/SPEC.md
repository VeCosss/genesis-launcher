# Technical Specification — Project Genesis v0.1

## Product vision
A polished, reliable Minecraft launcher for Windows and Linux. The visual identity combines original fantasy/adventure atmosphere with a practical, high-clarity desktop workflow.

## MVP user journey
1. User opens the launcher.
2. Launcher retrieves the official Mojang version manifest.
3. User chooses a release version.
4. User signs in through Microsoft OAuth.
5. Launcher resolves version metadata, downloads required libraries/assets/client jar and validates available hashes.
6. Launcher verifies a compatible Java runtime or provisions one.
7. Launcher constructs version-specific JVM and game arguments.
8. Launcher starts Minecraft and supervises the process.
9. Launcher captures logs and reports exit status.

## Functional requirements
- F-01: Fetch and parse the official version manifest.
- F-02: Browse release, snapshot and historical versions.
- F-03: Resolve version-specific metadata; do not hardcode a universal launch command.
- F-04: Download client, libraries and assets with retries and integrity validation when hashes are supplied.
- F-05: Microsoft OAuth authorization-code flow with PKCE; never request or store a Microsoft password.
- F-06: Store refresh/access credentials in the operating-system credential store.
- F-07: Detect/provision a Java runtime compatible with the selected Minecraft version.
- F-08: Build JVM/game arguments from version metadata and authenticated profile data.
- F-09: Launch and supervise the child process; stream stdout/stderr to logs.
- F-10: Persist profiles and settings locally.
- F-11: Support Windows and Linux from one codebase.

## Non-functional requirements
- NFR-01: UI must remain responsive during downloads and metadata resolution.
- NFR-02: Long-running operations must be cancellable and report progress.
- NFR-03: Rust core must not depend on React or UI state.
- NFR-04: Tauri IPC surface must be narrow and explicitly permissioned.
- NFR-05: Never execute shell strings assembled from untrusted input; launch processes with structured arguments.
- NFR-06: Never log OAuth tokens, client secrets or other credentials.
- NFR-07: Downloads must use temporary files and atomic replacement where practical.
- NFR-08: User data, saves and profiles must not be deleted during updates.

## Architecture
- `frontend`: presentation, navigation, local view state.
- `src-tauri/commands`: validated IPC boundary.
- `src-tauri/core`: platform-independent launcher domain logic.
- `src-tauri/platform`: OS-specific integrations.
- `src-tauri/database`: persistence and migrations.
- `src-tauri/services`: external metadata and download clients.

## Security model
- Microsoft OAuth authorization-code + PKCE.
- No password collection.
- OS credential vault for tokens.
- Tauri capabilities limited to required commands.
- Validate URLs, paths, metadata and archive entries.
- Verify official metadata hashes when provided.
- Do not permit arbitrary command execution from the frontend.
- Keep secrets out of logs and crash reports.

## Definition of done for Vanilla MVP
- A clean install can load the official manifest.
- User can select a supported release.
- User can authenticate with a Microsoft account that owns Minecraft: Java Edition.
- Launcher installs required artifacts and validates supplied checksums.
- Launcher selects a compatible Java runtime.
- Game launches with metadata-derived arguments.
- Process output and exit status are captured.
- Windows and Linux smoke tests pass.
