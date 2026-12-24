# Multiplayer Fix tools

Genesis includes a manual repair workspace for the Minecraft 1.16.5 multiplayer-menu issue.

## Authlib Fix

- Target: `%APPDATA%\\.minecraft\\libraries\\com\\mojang\\authlib\\2.1.28\\authlib-2.1.28.jar` on Windows.
- The user supplies a local `.jar` or `.zip`; Genesis does not download replacement libraries.
- Before replacement, Genesis validates that the archive can be read, checks every ZIP entry/CRC, verifies that `com/mojang/authlib/` classes exist, and computes SHA-1.
- The original file is copied to `authlib-2.1.28.jar.genesis-backup`. Its SHA-1 is checked before any replacement is made.
- The replacement is copied to a temporary file, validated again, and only then moved into place.
- The state record is stored under the Genesis application-data directory. It records the target, backup, original SHA-1, replacement SHA-1 and state.
- Changes are refused while Minecraft is running or being prepared.
- Rollback restores the backup only if the current file still matches the replacement hash recorded by Genesis. This avoids overwriting a later manual change.
- The backup is retained after rollback for recovery/re-application.

SHA-1 here verifies byte-for-byte consistency with the recorded copy; it does **not** prove that a third-party workaround is trustworthy or publisher-authentic. Only select a file from a source you trust.

## Multiplayer Mods catalogue

Genesis shows links to project/release pages and performs a filename-only presence check in `.minecraft/mods`. It never downloads, installs, updates or deletes mods. A matching filename is not proof that the mod is valid, compatible or safe.

## Offline-start

The launcher displays a manual, explicitly unstable troubleshooting procedure. It does not toggle the network adapter or change Windows network settings.

## JVM arguments

The Java settings page contains a blank general-purpose JVM argument field. No multiplayer workaround arguments are prefilled. Arguments are tokenized and passed directly to the Java process (not through a shell).

## Unified rollback

The Multiplayer Fix page offers one rollback action. It restores the Authlib backup when one exists and clears the Genesis custom JVM argument field. It does not delete manually installed mods or touch Microsoft/Xbox account settings.
