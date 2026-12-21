# Workspace Persistence + Themes & Settings

## Phase 1 — Workspace Persistence
- Save and restore open notebook tabs and tab order.
- Restore the last active tab and selected cell.
- Preserve unsaved notebook contents in the local session file.
- Restore workspace explorer root and recent notebook list.
- Reload clean, file-backed tabs from disk so external edits are not hidden by an older snapshot.
- Keep a one-generation session backup and attempt recovery when the primary session file is unavailable.
- Restart kernels as stopped after app relaunch; live Python processes are not serialized.

## Phase 2 — Themes & Settings
- Add Dark, Light, and NotebookX Midnight themes.
- Add an editor font-size preference (10–24 pt).
- Make notebook autosave configurable (15, 30, 60, 120, or 300 seconds).
- Apply changes immediately and persist settings with the workspace session.

## Session data locations
- Linux: `$XDG_CONFIG_HOME/notebookx/session.json`, falling back to `~/.config/notebookx/session.json`.
- Windows: `%APPDATA%\NotebookX\session.json`.

## Validation note
The source includes unit tests for workspace-state serialization and defaults. Build/test execution must be run on a machine with the Rust toolchain installed.
