# Genesis — Architecture

## Runtime boundaries

```text
React + TypeScript
  └── feature UI / view state
        │ narrow typed Tauri commands + events
        ▼
Rust application boundary
  ├── commands/       input validation, DTO mapping, authorization
  ├── profiles/       profile lifecycle and isolation
  ├── minecraft/      Mojang metadata, version resolution, install plan
  ├── downloads/      queue, retries, checksums, atomic writes
  ├── accounts/       Microsoft OAuth PKCE and token lifecycle
  ├── java/           discovery and compatibility
  ├── launcher/       launch argument construction and process supervision
  ├── database/       SQLite schema and migrations
  ├── services/       provider APIs and signed update metadata
  ├── diagnostics/    structured logs and reports
  └── platform/       Windows/Linux adapters
```

## Core rules
1. Domain modules do not import React, Tauri UI types or frontend state.
2. Tauri commands are a narrow boundary: validate inputs, call domain services, return typed DTOs.
3. Long operations emit task events with stable task IDs; UI can detach and reattach to task state.
4. Downloads write to temporary files, validate available hashes, then atomically promote files.
5. Never build shell command strings. Spawn the Java executable with a structured argument vector.
6. Secrets are stored in the OS credential vault. SQLite stores only non-secret account metadata.
7. Profiles are isolated. Shared libraries/assets may use a content-addressed cache; saves and profile config remain profile-owned.
8. Archive imports validate every normalized entry path and reject traversal, symlinks where unsafe, and unexpected sizes.
9. Updates are verified with a public-key signature; no embedded shared HMAC secret.
10. Destructive operations are explicit, scoped and recoverable where possible.

## Suggested persistence entities
- `profiles`: id, name, game_dir, created_at, updated_at
- `profile_game`: profile_id, minecraft_version, loader, loader_version, java_runtime_id
- `profile_settings`: profile_id, min_memory_mb, max_memory_mb, resolution, extra_game_options
- `profile_mods`: profile_id, project_id, version_id, file_path, enabled
- `launch_history`: id, profile_id, started_at, ended_at, exit_code, log_path
- `download_tasks`: id, kind, target, state, bytes_done, bytes_total, error
- `app_settings`: key, value_json

Tokens and refresh credentials are deliberately excluded from SQLite.

## Error model
Use typed domain errors (network, metadata, disk, integrity, authentication, java, process, unsupported platform). Convert them to stable frontend error codes plus safe user-facing messages. Keep detailed context in redacted logs.
