# Genesis Library Scanner & Importer — implementation stage

## Source model
TLauncher is treated as the launcher application only. Minecraft data is scanned from `.minecraft`, primarily:
- Windows: `%APPDATA%\.minecraft`
- Linux: `~/.minecraft`
- Any additional `.minecraft` directory entered by the user in Library.

The scanner does not inspect or modify TLauncher installation files.

## Implemented
- `library::scanner`: standard + caller-supplied roots, `versions/<id>/<id>.json` discovery, loader classification, counts for mods and worlds, and warnings for missing assets/libraries.
- `library::detector`: recognizes Vanilla, Forge, Fabric, NeoForge, Quilt and OptiFine using version ID, `mainClass`, inheritance and library coordinates.
- `library::importer`: copies the selected version directory and optional `mods`, `config`, `resourcepacks`, `shaderpacks`, and `saves` folders into Genesis app data. Symlinks are skipped. Failed copies clean up the partially created instance.
- `library.json`: persists the Genesis instance catalog.
- Tauri commands: `scan_minecraft_locations`, `import_minecraft_instance`, `get_library_instances`.
- Library screen: scan, add a custom root path, review detections, import, and view previously imported instances.

## Current boundaries
- The importer copies per-instance files only. It intentionally does not copy `.minecraft/assets` or `.minecraft/libraries`; the future runtime/download manager must implement a shared cache and resolve version libraries/assets safely.
- Saves are not copied by default in the UI because a conventional `.minecraft/saves` directory is commonly shared between profiles. The import operation supports opting in.
- Detection currently requires a matching `versions/<id>/<id>.json`. It does not yet interpret every launcher-specific profile format or arbitrary `gameDir` values in `launcher_profiles.json`.
- The current persistent catalog is JSON under the app data directory; it can be migrated to the project's planned SQLite layer.
- No end-to-end compile or runtime test was possible in this environment: `cargo` is not installed and `npm ci` did not complete before timeout. Run the verification commands below on the development machine.

## Verify on Windows PowerShell
From the project root:
```powershell
npm ci
npm run build
cd src-tauri
cargo check
cd ..
npm run tauri dev
```

In Genesis: open **Библиотека**, press **Сканировать .minecraft**, inspect the detected installations, then import one. Verify that the original `%APPDATA%\\.minecraft` tree has not changed and that the new instance appears under the Genesis app-data directory.
