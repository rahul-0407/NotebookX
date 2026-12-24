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
- Python 3.10 or newer is required; NotebookX attempts a per-user `winget` installation if it is missing. `jupyter_client` and `ipykernel` do not need to be installed beforehand.
- An internet connection is needed only when NotebookX has to install the Jupyter packages for the first time.

### Automatic first-run Python setup

On first launch, NotebookX checks whether the selected or detected Python can start a Jupyter kernel. If not, it creates `%USERPROFILE%\notebookx-python`, installs `jupyter_client` and `ipykernel` in the background, saves that interpreter, and reuses it on future launches. You do not need to open Settings, run PowerShell, select Python, or repeat the setup.

NotebookX does not modify an existing system Python installation. If Python 3.10+ is missing, it attempts a silent per-user installation with Windows Package Manager (`winget`) when available. If `winget` is unavailable or blocked by policy, install Python once and reopen NotebookX. Advanced interpreter selection remains available in Settings but is optional for normal use.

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
