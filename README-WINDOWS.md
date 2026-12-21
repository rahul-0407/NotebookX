# NotebookX — Windows

Windows distribution of NotebookX. This is a separate platform package; the Linux distribution is delivered separately.

## Requirements
- Windows 10/11 x64
- Rust stable toolchain (for building from source)
- Python 3 installed and available through the Python launcher (`py`)
- Jupyter and ipykernel installed in the Python environment used by NotebookX

Install Python bridge dependencies in PowerShell:

```powershell
py -m pip install jupyter_client ipykernel
py -m ipykernel install --user --name python3 --display-name "Python 3"
```

## Python detection and IntelliSense

NotebookX first looks for Python on PATH. If it is not found, it can resolve the Python 3 interpreter through the Windows `py.exe -3` launcher. Jupyter can be detected either through `jupyter.exe` on PATH or as the `jupyter` Python module. After starting a notebook kernel, use **Python IntelliSense** under a code cell to request live completions from that kernel. Suggestions can include imported-library names and variables created in earlier cells; hover for signatures when available.

## Build and run

Open PowerShell in this project directory:

```powershell
cargo fmt --check
cargo check --locked
cargo test --locked
python tests/jupyter_bridge_smoke.py
cargo run
```

For an optimized executable:

```powershell
cargo build --release --locked
```

The executable is created at `target\release\notebookx.exe`.

## Workspace persistence and settings

NotebookX restores open tabs and unsaved notebook content on startup. It remembers the active tab, selected cells, workspace folder, recent notebooks, theme, editor font size, and autosave interval. Python kernel processes are deliberately restarted after reopening the app.

Session settings are stored at `%APPDATA%\NotebookX\session.json`.
