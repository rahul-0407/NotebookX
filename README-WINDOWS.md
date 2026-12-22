# NotebookX — Windows

Windows distribution of NotebookX. This is a separate platform package; the Linux distribution is delivered separately. See the [main README](README.md) for the shared project overview and release status.

## Install the prebuilt Windows application

1. Download `notebookx-windows-x64` from the successful [GitHub Actions](https://github.com/rahul-0407/NotebookX/actions) workflow or the Windows asset attached to a published [GitHub Release](https://github.com/rahul-0407/NotebookX/releases).
2. Extract the ZIP archive.
3. Open PowerShell in the extracted folder and run:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\install.ps1
```

The installer is per-user and does not require administrator privileges. It installs NotebookX to `%LOCALAPPDATA%\Programs\NotebookX`, creates Start Menu and Desktop shortcuts, and adds an **Open with NotebookX** entry for `.ipynb` files without replacing your current default application. To uninstall, use **Start Menu → NotebookX → Uninstall NotebookX**. Your notebooks and saved settings in `%APPDATA%\NotebookX\` are preserved.

## Requirements
- Windows 10/11 x64
- Rust stable toolchain (only when building from source)
- Python 3.10 or newer is recommended
- `jupyter_client` and `ipykernel` installed in the Python environment selected in NotebookX

### Set up Python once

Create a dedicated environment in PowerShell:

```powershell
py -3 -m venv "$env:USERPROFILE\notebookx-python"
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
python -m pip install --upgrade pip
python -m pip install jupyter_client ipykernel
```

You do **not** need to activate this environment every time you open NotebookX. In **Settings → Python environment**, use **Browse…** to select:

```text
%USERPROFILE%\notebookx-python\Scripts\python.exe
```

Click **Test & Apply**. NotebookX saves the selected executable and uses it for the Jupyter bridge and the Python kernel. No separate kernelspec registration command is required. You can also use **Auto-detect** to try the current environment, the `notebookx-python` folder, common `.venv`/`venv` folders, and Python on PATH / the `py.exe` launcher.

If you choose a different Python installation, install `jupyter_client` and `ipykernel` into that exact interpreter. Settings displays a message when either dependency is missing.

## Python detection and IntelliSense

The interpreter selector is the source of truth for Python and Jupyter detection. Kernel startup uses the selected interpreter directly, even if the registered `python3` kernelspec points to another Python installation. After starting a notebook kernel, use **Python IntelliSense** under a code cell to request live completions from that kernel. Suggestions can include imported-library names and variables created in earlier cells; hover for signatures when available.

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
