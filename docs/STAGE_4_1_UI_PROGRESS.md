# Genesis Stage 4.1 — Custom Window & Download Progress

## Window shell
- Main launcher window uses a custom frameless Tauri window.
- Main window dimensions are fixed at 1440×900; resizing is disabled.
- The custom header provides minimize, fullscreen toggle, and close controls.
- The top header is draggable.

## Launch controls
- PLAY remains in its own fixed-width button.
- During preparation, PLAY changes to `ОТМЕНА` and calls `cancel_game_launch`.
- A separate progress panel appears to the right of PLAY.
- Progress events include phase, current file, count, percentage, and measured transfer speed.
- File transfers stream to a `.genesis-part` file, verify SHA-1, and rename into place only after verification.
- Cancelling aborts the active request/stream, removes its partial file, and preserves completed verified files.
- Progress percentage is task/file-count based, not byte-weighted across the entire install; per-file speed is measured from transferred bytes.

## Validation notes
- Frontend source and Tauri config were updated.
- `npm ci` timed out in the build environment, so a complete TypeScript/Vite build could not be run here.
- Cargo is not installed in the build environment, so Rust compilation could not be run here.
- Run `npm ci`, `npm run build`, `cd src-tauri; cargo check`, and `npm run tauri dev` on the Windows development machine.


## UI alignment follow-up
- Expanded the hero copy to the full banner width so the progress panel can extend to the right edge.
- Aligned the progress panel to the top of the launch row and raised it slightly.
- Tightened vertical spacing above the launch controls to prevent the controls from slipping below the hero banner.
