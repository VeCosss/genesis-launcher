# Genesis — Delivery Roadmap

## Phase 0 — Foundation
- [x] Tauri 2 + React + TypeScript starter
- [x] Official Minecraft version manifest command
- [x] Initial product direction and architecture boundaries
- [x] Domain module skeletons
- [ ] Verify clean builds on Windows and Linux

## Phase 1 — Vanilla installation pipeline
- [ ] Version manifest cache with ETag/Last-Modified handling
- [ ] Version metadata resolver, including inheritance rules
- [ ] Artifact planner for client, libraries and assets
- [ ] Download queue with retry, cancellation, progress and hash validation
- [ ] Integrity checker and atomic file placement

## Phase 2 — Java and launch
- [ ] Java discovery and compatibility matrix
- [ ] Runtime provisioning strategy
- [ ] Metadata-derived JVM/game arguments
- [ ] Process supervisor, stdout/stderr capture and exit status
- [ ] End-to-end Vanilla launch smoke tests

## Phase 3 — Profiles and authentication
- [ ] SQLite migrations and profile CRUD
- [ ] Per-profile game directories and shared artifact cache
- [ ] Microsoft OAuth authorization-code + PKCE
- [ ] OS credential vault integration

## Phase 4 — Modded ecosystem
- [ ] Fabric and Quilt
- [ ] Forge and NeoForge
- [ ] Modrinth integration
- [ ] CurseForge integration subject to API terms and access
- [ ] Safe modpack import/export

## Phase 5 — Release quality
- [ ] Signed updater and rollback strategy
- [ ] Diagnostics bundle with secret redaction
- [ ] Accessibility and localization pass
- [ ] Windows/Linux packaging, signing and release automation


## Stage 0.3 — Player experience
- Mojang Java username lookup and 3D skin preview via Crafatar.
- Curated official Minecraft news links; no fabricated live headlines.
- Performance dashboard with a real telemetry-file reader and stale-data detection. An in-game mod/bridge writer remains future work.
