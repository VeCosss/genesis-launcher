# Genesis Game Telemetry Bridge

Genesis deliberately does not invent FPS values or pretend that the launcher can inspect Minecraft render statistics without an in-game integration. The Performance page reads a small JSON file written by a compatible Fabric/Forge client-side bridge.

## File location

`<Tauri app data>/Genesis/telemetry.json` (on Windows, typically `%APPDATA%/dev.projectgenesis.launcher/Genesis/telemetry.json`; exact app-data location is provided by Tauri).

## JSON schema

```json
{
  "fps": 120,
  "frameTimeMs": 8.3,
  "cpuPercent": 24.5,
  "memoryMb": 4096,
  "timestamp": 1798110000
}
```

`timestamp` is Unix time in seconds. Update the file every 1–2 seconds. Genesis considers data live for at most 8 seconds; older values are shown as disconnected. Write atomically (temporary file then rename) to avoid partial reads. The launcher currently implements the reader and UI only; the in-game Fabric/Forge writer is a separate component and is not included in this stage.
