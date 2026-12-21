# NotebookX for Windows

NotebookX is a lightweight native notebook desktop application built with Rust and connected to real Jupyter kernels. This guide covers the Windows 10/11 x64 build.

> **Project status:** Windows builds are currently distributed as preview ZIP artifacts from GitHub Actions. A signed installer and a fully validated stable release are still being prepared.

## Download

- [NotebookX GitHub Releases](https://github.com/rahul-0407/NotebookX/releases) — permanent downloads will be published here when a stable release is available.
- [GitHub Actions](https://github.com/rahul-0407/NotebookX/actions/workflows/build.yml) — until then, open the latest successful build and download the `notebookx-windows-x64` artifact.

Extract the ZIP to a folder you can write to, such as `C:\Users\<you>\Apps\NotebookX`.

## Requirements

- Windows 10 or Windows 11, 64-bit.
- Python 3 installed from [python.org](https://www.python.org/downloads/windows/).
- The Python Launcher (`py`) available in PowerShell.
- `jupyter_client` and `ipykernel` installed in the Python environment used to launch NotebookX.

Rust is required only if you are building NotebookX from source; it is not required to run the prebuilt executable.

## First-time Python setup

NotebookX uses a separately installed Python environment for kernel execution. The current build discovers Python and Jupyter from the environment inherited by the NotebookX process. For reliable kernel startup, create and activate a dedicated environment and launch NotebookX from the same PowerShell window.

### 1. Check Python

```powershell
py --version
```

If the command is not found, install Python 3 from python.org and enable the Python Launcher during installation.

### 2. Create a virtual environment

Run once:

```powershell
py -3 -m venv "$env:USERPROFILE\notebookx-python"
```

### 3. Activate the environment

```powershell
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
```

If PowerShell blocks script activation, change the policy for this PowerShell process only:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
```

### 4. Install the Jupyter bridge dependencies

```powershell
python -m pip install --upgrade pip
python -m pip install jupyter_client ipykernel
python -m ipykernel install --user --name python3 --display-name "Python 3"
```

Confirm that the dependencies can be imported:

```powershell
python -c "import jupyter_client, ipykernel; print('Jupyter dependencies OK')"
python -c "from jupyter_client.kernelspec import KernelSpecManager; print('\\n'.join(KernelSpecManager().find_kernel_specs().keys()))"
```

## Launch NotebookX

Keep the virtual environment activated. In the same PowerShell window, change to the folder where you extracted the application and run:

```powershell
.\NotebookX.exe
```

> **Important:** Do not launch the current preview build from a desktop shortcut if you need the dedicated virtual environment. A desktop launch may not inherit the activated environment's `PATH`, which can prevent Python/Jupyter discovery. A persistent interpreter selector and a desktop launcher that uses the selected interpreter are planned improvements.

## Features

- Open, edit, and save Jupyter `.ipynb` notebooks.
- Execute Python code through real Jupyter kernels.
- Separate kernel sessions for open notebook tabs.
- Code, Markdown, and Raw cells.
- Supported text, HTML, PNG, and JPEG outputs.
- Markdown preview and Python syntax highlighting.
- Cell insertion, duplication, deletion, movement, and run-all.
- Notebook-wide Find and Replace.
- Kernel-backed Python completions, including names from previous cells and imported modules. Completions are currently requested explicitly from the cell interface.
- Workspace restoration, recent notebooks, and remembered application settings.
- Dark, Light, and Midnight themes, editor font-size setting, and autosave interval.
- Kernel start, restart, shutdown, and clear-output actions.

## Workspace and session data

NotebookX remembers open tabs, active tab, selected cells, workspace folder, recent notebooks, unsaved notebook contents, and application preferences.

Python kernel processes are deliberately not restored after the application closes. Start each notebook's kernel again after reopening NotebookX.

Session settings are stored in:

```text
%APPDATA%\NotebookX\session.json
```

## Build from source

Install Rust stable and Cargo, then open PowerShell in the cloned repository. Activate the Python environment described above and run:

```powershell
cargo fmt --check
cargo check --locked
cargo test --locked
python tests/jupyter_bridge_smoke.py
cargo run
```

Build the optimized Windows executable:

```powershell
cargo build --release --locked
```

The native executable is created at:

```text
target\release\notebookx.exe
```

## Troubleshooting

### Kernel does not start

Activate the dedicated environment in the same PowerShell window used to launch NotebookX, then check Python and Jupyter:

```powershell
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
Get-Command python
Get-Command jupyter
python -c "import jupyter_client, ipykernel; print('Jupyter dependencies OK')"
python -c "from jupyter_client.kernelspec import KernelSpecManager; print('\\n'.join(KernelSpecManager().find_kernel_specs().keys()))"
```

If imports fail, reinstall the bridge dependencies inside the activated environment:

```powershell
python -m pip install --upgrade jupyter_client ipykernel
```

### `Activate.ps1` is blocked

Use a process-scoped execution-policy change; it affects only the current PowerShell process:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
```

### Python works in PowerShell but not in NotebookX

Make sure NotebookX was launched from that same activated PowerShell window. The current preview build discovers Python/Jupyter from the process environment. A future interpreter selector will remove this manual activation requirement.

### Notebook tabs return, but the kernel is stopped

This is expected. Workspace state and notebook contents are restored, but running Python kernel processes are not persisted across application restarts. Start the notebook's kernel again.

## Current limitations

NotebookX is a native Rust/egui notebook client inspired by Jupyter Notebook. It is not the complete Jupyter Notebook 7 web application or JupyterLab, and it does not currently support the full JupyterLab extension, terminal, debugger, widget-manager, and collaboration ecosystem. Supported output formats are a subset of the full Jupyter display protocol.

A signed Windows installer and clean-machine installation validation are still pending.

## License

NotebookX is distributed under the [MIT License](https://github.com/rahul-0407/NotebookX/blob/main/LICENSE).

## Project

[NotebookX on GitHub](https://github.com/rahul-0407/NotebookX)
