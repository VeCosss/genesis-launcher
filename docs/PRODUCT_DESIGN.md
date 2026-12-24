# Genesis — Product & UX Direction

## Product principle
A completely new launcher experience. Legacy launchers are reference material only; their UI, branding and implementation are not copied. The old repositories are not modified.

## Visual direction
- Original Minecraft-fantasy atmosphere, not a recreation of the vanilla game UI.
- Hybrid layout: expressive discovery/dashboard surfaces, compact utility screens.
- Dark stone/ink surfaces, restrained warm highlights, readable typography and clear status colors.
- Decorative art must never obscure installation state, progress, errors or primary actions.
- Responsive desktop layout for Windows and Linux; keyboard navigation and visible focus states are required.

## Information architecture

### Home
- Primary action: launch the currently selected profile.
- Selected profile summary: game version, loader, Java status and last played.
- Recent profiles and launch history.
- News/announcements are optional and must not block launch functionality.

### Profiles
- Create, duplicate, rename, export and remove profiles.
- Each profile owns its Minecraft version, loader, Java selection, memory limits, mods, resource packs, shader packs and game directory.
- Profile removal must explain exactly what data will be removed. Saves are protected by default.

### Catalog
- Separate discovery for mods, modpacks, resource packs and shaders.
- Provider attribution, supported game versions, loader compatibility and source links.
- Install into a selected profile; never silently modify another profile.

### Downloads
- Queue, per-task progress, speed, retry, pause/cancel where supported, and clear failure reasons.
- Downloads continue independently of the visible screen.

### Settings
- Game directory, Java runtimes, memory defaults, appearance, language, network/proxy and diagnostics.
- Advanced settings remain separate from safe defaults.

## UX states
Every asynchronous feature must define: idle, loading, success, empty, recoverable error, fatal error and cancelled states. Progress must be determinate when total size is known and indeterminate otherwise.

## Accessibility and usability
- Keyboard-operable navigation and controls.
- Tooltips supplement labels; they never replace essential labels.
- Confirm destructive actions and show the affected profile/path.
- Do not use color as the only status indicator.
