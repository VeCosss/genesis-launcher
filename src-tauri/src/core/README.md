# Core modules

Domain logic belongs here and must remain independent of React and Tauri UI details.

Planned modules:
- `versions`: official version manifest and per-version metadata
- `downloads`: concurrent downloads, retries, checksum validation, atomic writes
- `assets`: asset index and object resolution
- `libraries`: OS rules, native classifiers and classpath construction
- `runtime`: Java detection and provisioning
- `auth`: Microsoft OAuth + Xbox + Minecraft Services token exchange
- `profiles`: isolated game instances and profile persistence
- `process`: structured process launch and lifecycle supervision
