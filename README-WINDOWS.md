# NotebookX — Windows

Windows distribution of NotebookX. This is a separate platform package; the Linux distribution is delivered separately. See the [main README](README.md) for the shared project overview and release status.

## Install the prebuilt Windows application

**Recommended installer:** Download [`NotebookX-Setup-x64.exe`](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-Setup-x64.exe) from the latest GitHub Release and run it. The installer is per-user, does not require administrator access, creates a Start Menu shortcut and optionally creates a Desktop shortcut. It registers **Open with NotebookX** for `.ipynb` files without replacing your current default application.

**Portable/manual alternative:** Download [`NotebookX-windows-x64.zip`](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-windows-x64.zip), extract it, open PowerShell in the extracted folder and run:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\install.ps1
```

To uninstall the installer build, use **Windows Settings → Apps → Installed apps → NotebookX**. For the portable/manual package, use **Start Menu → NotebookX → Uninstall NotebookX**. Your notebooks and saved settings are preserved.

## Requirements
- Windows 10/11 x64
- Rust stable toolchain (only when building from source)
- Python 3.10 or newer is recommended
- `jupyter_client` and `ipykernel` installed in the Python environment selected in NotebookX

### Set up Python once

The packaged application includes a setup helper, so you do not need to type PowerShell commands:

1. Open NotebookX and go to **Settings → Python environment**.
2. Click **Set up Python for NotebookX** and allow the helper to finish.
3. Return to NotebookX, click **Auto-detect**, then **Test & Apply**.

The helper creates `%USERPROFILE%\notebookx-python` and installs `jupyter_client` and `ipykernel` into it. The installer also adds **Start Menu → NotebookX → Set up Python for NotebookX**. For the portable ZIP, the same `setup-python.ps1` helper is included beside `NotebookX.exe`.

If Python itself is not installed, the helper explains how to install Python 3.10 or newer. You do not need to activate the environment each time you open NotebookX. The selected interpreter is saved and reused by subsequent launches.

The packaged release executable uses the Windows GUI subsystem and should not open a separate Command Prompt window. Debug builds launched with `cargo run` may still use the developer terminal.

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
