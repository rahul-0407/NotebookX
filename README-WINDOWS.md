# NotebookX — Windows

Windows x64 portable distribution of NotebookX. Linux is packaged separately. See the [main README](README.md) for the project overview and downloads.

## Download and run

1. Download `NotebookX-windows-x64.zip` from the [latest GitHub Release](https://github.com/rahul-0407/NotebookX/releases/latest).
2. Extract the ZIP to a folder where you have write access.
3. Double-click `NotebookX.exe`.

This first public release is portable. It does not include a Setup wizard, Start Menu shortcut creator, or automatic `.ipynb` file-association registration. You can create a Windows shortcut manually from `NotebookX.exe` if desired.

The release executable uses the Windows GUI subsystem and should not open a separate Command Prompt window. Windows may show a SmartScreen unknown-publisher warning because the executable is not code-signed.

## Requirements

- Windows 10/11 x64
- Python 3.10 or newer
- Internet connection for the first-time Jupyter dependency setup
- Rust stable toolchain only when building from source

Python itself is not bundled. If Python 3.10+ is missing, NotebookX attempts a silent per-user installation with Windows Package Manager (`winget`) when available. If `winget` is unavailable or blocked by policy, install Python once and reopen NotebookX.

## Automatic first-run Python setup

On first launch, NotebookX checks whether the selected or detected Python can start a Jupyter kernel. If not, it creates `%USERPROFILE%\\notebookx-python`, installs `jupyter_client` and `ipykernel` in the background, saves that interpreter, and reuses it on future launches.

You do not need to open Settings, run PowerShell, select Python, or repeat the setup. NotebookX does not modify an existing system Python installation. Advanced interpreter selection remains available in Settings but is optional for normal use.

## Python and IntelliSense

Kernel startup uses the selected interpreter directly, even if the registered `python3` kernelspec points to another Python installation. After starting a notebook kernel, use **Python IntelliSense** under a code cell to request live completions from that kernel.

## Build and run from source

Open PowerShell in the project directory:

```powershell
cargo check --locked
cargo test --locked
python tests/jupyter_bridge_smoke.py
cargo run
```

For an optimized executable, run `cargo build --release --locked`. The executable is created at `target\\release\\notebookx.exe`.

## Workspace persistence and settings

NotebookX restores open tabs and unsaved notebook content on startup. It remembers the active tab, selected cells, workspace folder, recent notebooks, theme, editor font size, and autosave interval. Python kernel processes are restarted after reopening the app.

Session settings are stored at `%APPDATA%\\NotebookX\\session.json`.
