# Genesis Stage 4.3 — Launch Strip & Smoothed Download Speed

## Home launch controls

The home hero now uses one horizontal launch strip in this order:

1. Progress panel (fills the remaining width)
2. Minecraft version selector
3. PLAY / CANCEL button

The progress panel remains visible while idle and changes to live launch status while preparing the selected Minecraft version. The version selector is disabled while a launch is active. PLAY changes to CANCEL during preparation and keeps using the existing `cancel_game_launch` command.

## Download speed display

The frontend keeps speed samples from the last three seconds and displays their average. The text is refreshed at most once per second, independently of progress percentage updates. While there are not enough samples, the UI displays `Расчёт скорости…`; when no recent transfer samples remain, it displays `Ожидание данных` rather than `--`.

The Rust launcher continues emitting the measured per-file transfer rate in `launch-progress`; this stage smooths the presentation and does not fabricate a rate when no bytes are being transferred.

## Verification

Run from the project root:

```powershell
npm ci
npm run build
cd src-tauri
cargo check
cd ..
npm run tauri dev
```

Check that the hero row order is Progress | Versions | PLAY, the progress panel fills available horizontal space, the version cannot be changed during download, and the displayed speed changes no more than once per second.
