# NotebookX Workspace & Multi-Tab Update

## Included
- Multiple notebooks open in a single window using a document tab strip.
- Switching tabs preserves each notebook's cells, path, dirty state, selected cell, and Markdown edit/preview state.
- New blank notebook tabs.
- Close-tab flow with Save and close / Discard changes / Cancel.
- Unsaved markers on modified tabs.
- Autosave attempts for all modified, named notebook tabs.
- Refined dark theme, spacing, selected-state contrast, and clearer file sidebar labels.
- Python environment details are collapsed by default to keep the notebook canvas focused.

## Kernel behavior in this version
A single Jupyter kernel session is shared by the active document tabs. Switching tabs does not create an isolated Python namespace. Independent per-notebook kernel sessions are a follow-up task.

## Build
Run `cargo fmt`, `cargo test`, and `cargo run` on the target Linux system.
