# NotebookX — Linux

Linux distribution of NotebookX. This is a separate platform package; the Windows distribution is delivered separately.

## Requirements
- Rust stable toolchain (for building from source)
- Python 3
- Jupyter and ipykernel available on PATH

Install the Python bridge dependencies in your preferred environment:

```bash
python3 -m pip install jupyter_client ipykernel
python3 -m ipykernel install --user --name python3 --display-name "Python 3"
```

## Workspace persistence and settings

NotebookX automatically restores the previous workspace on startup. The saved session includes open notebook tabs (including unsaved notebook contents), the active tab, selected cells, workspace folder, recent notebooks, and application preferences. Python kernel processes are intentionally not restored; start each notebook's kernel after reopening the app.

Session settings are stored locally:
- Linux: `$XDG_CONFIG_HOME/notebookx/session.json`, or `~/.config/notebookx/session.json` when `XDG_CONFIG_HOME` is not set.
- Windows: `%APPDATA%\NotebookX\session.json`.

Use **Settings** in the toolbar to select Dark, Light, or Midnight theme, adjust code font size, and change autosave frequency.

## Python IntelliSense

Start the active notebook's kernel, then use **Python IntelliSense** under a Python cell. NotebookX asks the live Jupyter kernel for completions at the end of that cell. This includes names created by earlier cells and imported libraries. Hover a suggestion to see a function signature when the kernel provides one. The existing lightweight local word suggestions remain available without a running kernel.

IntelliSense requests are explicit (button-driven) rather than being sent on every keystroke, so typing does not block on repeated kernel round-trips. A suggestion is only applied when the source cell still matches the text used for the request.

## Reliability and validation

Notebook saves use a same-directory temporary file and a rollback strategy for replacing an existing notebook on Windows. Autosave uses the same save path. The active Python kernelspec is selected by Python language/name rather than alphabetical order. Kernel shutdown has a bounded wait so a wedged bridge cannot prevent the app from closing.

The repository includes `tests/jupyter_bridge_smoke.py`, a real-kernel test for bridge startup, execution, live namespace completion, built-in completion, and shutdown. The GitHub Actions matrix runs this smoke test and the Rust check/test suite on both Windows and Linux.

## Build and run

```bash
cargo fmt --check
cargo check --locked
cargo test --locked
cargo run
```

For an optimized binary:

```bash
cargo build --release
```

The binary is created at `target/release/notebookx`.

## Jupyter-style interface

The native app uses a Jupyter Notebook-inspired document header, menu bar, compact toolbar, file browser, `In [ ]:` / `Out [ ]:` prompts, selected-cell styling, and command/edit mode. `Esc` enters command mode, `Enter` enters edit mode, and `Shift+Enter` runs the current cell and selects the next one. A new notebook starts with one empty code cell.

This is a native Rust/egui implementation of Jupyter's familiar interaction patterns, not a pixel-perfect copy of the browser-based Jupyter Notebook 7 application. It does not load JupyterLab extensions or implement every browser UI component.

## Jupyter Notebook-style interface (0.3.0)

NotebookX now uses a Jupyter Notebook-inspired layout: a notebook title/status header, conventional File/Edit/View/Run/Kernel/Settings/Help menus, a compact toolbar, a file browser, input/output prompts, and command/edit mode (`Esc` / `Enter`). `Shift+Enter` runs a cell and selects the next one. New notebooks start with an empty Code cell.

The native UI follows Jupyter Notebook 7 interaction patterns but is not a pixel-identical copy of the browser application and does not support every JupyterLab extension.
