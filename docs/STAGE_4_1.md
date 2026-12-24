# Genesis Stage 4.1 — Window HUD and Download Progress

- Main launcher, Settings and Developer Console use custom frameless title bars.
- Window dimensions are fixed; the maximize control is shown disabled to communicate the fixed layout.
- PLAY remains on the left; a separate progress card appears to its right while preparing the game.
- PLAY becomes the cancellation control during preparation.
- Mojang asset/library downloads stream to `.genesis-part` files, report current file, transfer speed and progress, validate SHA-1, and atomically rename completed files.
- Cancellation is checked during network waits and streamed chunks. Partial files are removed; already verified files remain cached.

Build verification: frontend dependencies could not be fully installed in this packaging environment, and Cargo is unavailable here. Run `npm ci`, `npm run build`, `cd src-tauri; cargo check`, then `npm run tauri dev` on the development machine.
