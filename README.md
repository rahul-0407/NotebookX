# NotebookX

A lightweight, native desktop notebook application built with Rust and connected to real Jupyter kernels. NotebookX is designed for people who want a focused place to create, edit, and run Python notebooks on Linux and Windows.

[![Build NotebookX](https://github.com/rahul-0407/NotebookX/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/rahul-0407/NotebookX/actions/workflows/build.yml)

> **Project status:** NotebookX is under active development. Linux and Windows builds are produced by GitHub Actions, but installers and a fully validated stable release are still being prepared. Read the platform-specific setup instructions below before using a build.

## Contents

- [Features](#features)
- [Download NotebookX](#download-notebookx)
- [First-time setup](#first-time-setup)
  - [Linux](#linux)
  - [Windows](#windows)
- [How to launch NotebookX](#how-to-launch-notebookx)
- [Workspace, settings, and kernels](#workspace-settings-and-kernels)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Build from source](#build-from-source)
- [Troubleshooting](#troubleshooting)
- [Current limitations](#current-limitations)
- [Contributing and feedback](#contributing-and-feedback)
- [License](#license)

## Features

- Create, open, edit, and save Jupyter `.ipynb` notebooks.
- Run Python code through real Jupyter kernels.
- Keep a separate kernel session for each open notebook tab.
- Work with Code, Markdown, and Raw cells.
- Render text output, supported HTML output, and PNG/JPEG images.
- Use Markdown preview and Python syntax highlighting.
- Manage cells: add, duplicate, delete, move, run one cell, or run all cells.
- Use notebook-wide Find and Replace.
- Request Python completions from the active kernel, including names from earlier cells and imported modules. Completion is currently button-driven, not an automatic popup on every keystroke.
- Restore open tabs, active tab, selected cells, workspace folder, recent notebooks, and unsaved notebook contents after restarting the application.
- Choose Dark, Light, or Midnight theme and adjust editor font size and autosave interval.
- Use kernel controls to start, restart, stop, and clear notebook outputs.

## Download NotebookX

NotebookX provides separate Linux and Windows builds from the same shared source code.

**Stable GitHub Releases:** [Open NotebookX Releases](https://github.com/rahul-0407/NotebookX/releases)

A permanent public release has not yet been published. Until one is available, you can download the latest successful CI build from [GitHub Actions](https://github.com/rahul-0407/NotebookX/actions/workflows/build.yml):

1. Open the latest successful **Build NotebookX** workflow run.
2. Scroll to **Artifacts**.
3. Download the artifact for your operating system:
   - `notebookx-linux-x64` for 64-bit Linux.
   - `notebookx-windows-x64` for 64-bit Windows.
4. Extract the downloaded archive. Follow the matching setup instructions below before starting the application.

> GitHub Actions artifacts are temporary and expire according to the workflow retention setting. They are not permanent release downloads. When a version is published on the Releases page, that page will contain the permanent Linux and Windows files.

## First-time setup

NotebookX is a native desktop application, but Python execution is provided by a separately installed Python environment and Jupyter kernel. **Install the bridge dependencies once, then launch NotebookX from a terminal where that Python environment is activated.** This is important: the current application discovers Python/Jupyter using the process `PATH`; a desktop-menu launch may not inherit your virtual environment's `PATH`.

### Linux

Tested build target: 64-bit Linux (`x86_64`). The release binary is built on Ubuntu and is intended for compatible Linux distributions. A desktop session with X11 or Wayland support is required.

#### 1. Install Python and virtual-environment support

On Debian, Ubuntu, or Kali Linux:

```bash
sudo apt update
sudo apt install -y python3 python3-venv python3-pip
```

#### 2. Create a dedicated Python environment

You only need to do this once:

```bash
python3 -m venv "$HOME/notebookx-python"
```

#### 3. Activate it and install Jupyter dependencies

Run these commands in the same terminal session:

```bash
source "$HOME/notebookx-python/bin/activate"
python -m pip install --upgrade pip
python -m pip install jupyter_client ipykernel
python -m ipykernel install --user --name python3 --display-name "Python 3"
```

Keep this environment: NotebookX uses the Python/Jupyter executables made available on `PATH` by activation.

#### 4. Extract and run the Linux build

Extract `notebookx-linux-x64.tar.gz`. Open a terminal in the extracted folder and run:

```bash
source "$HOME/notebookx-python/bin/activate"
chmod +x ./notebookx
./notebookx
```

**Important:** Launch the app from the activated terminal for now. If you launch it from the desktop menu or file manager, the process may not see the virtual environment and the kernel may fail to start. A built-in interpreter selector and desktop launcher are planned improvements.

### Windows

Supported target: Windows 10/11, 64-bit. Use PowerShell for the setup commands.

#### 1. Install Python

Install Python 3 from [python.org](https://www.python.org/downloads/windows/) and enable the Python Launcher (`py`) during installation. Confirm it is available:

```powershell
py --version
```

#### 2. Create a dedicated virtual environment

You only need to do this once:

```powershell
py -3 -m venv "$env:USERPROFILE\notebookx-python"
```

#### 3. Activate it and install Jupyter dependencies

Run these commands in the same PowerShell window:

```powershell
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
python -m pip install --upgrade pip
python -m pip install jupyter_client ipykernel
python -m ipykernel install --user --name python3 --display-name "Python 3"
```

If PowerShell blocks activation scripts, allow activation for this terminal only, then activate the environment again:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
```

#### 4. Extract and run the Windows build

Extract `notebookx-windows-x64.zip`. In the same activated PowerShell window, change to the extracted folder and run:

```powershell
.\NotebookX.exe
```

**Important:** Launch the app from the activated PowerShell window for now. A desktop shortcut may not inherit the virtual environment's `PATH`; a built-in interpreter selector and properly configured launcher are planned improvements.

## How to launch NotebookX

For reliable kernel discovery, start the application from the terminal session where the NotebookX Python environment is active.

| Platform | Launch command |
|---|---|
| Linux | `./notebookx` |
| Windows PowerShell | `./NotebookX.exe` |

The commands above assume that you have already activated the `notebookx-python` environment and are in the folder containing the executable.

## Workspace, settings, and kernels

- NotebookX restores the previous workspace, including open tabs, active tab, selected cells, recent notebooks, workspace folder, and unsaved notebook contents.
- Kernel processes are **not** restored after the app closes. Start the kernel for each notebook again after reopening NotebookX.
- Each open notebook tab has its own kernel session.
- Session data is stored locally:
  - Linux: `${XDG_CONFIG_HOME:-$HOME/.config}/notebookx/session.json`
  - Windows: `%APPDATA%\NotebookX\session.json`
- The Settings menu provides Dark, Light, and Midnight themes, editor font size, and autosave interval.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Esc` | Enter command mode |
| `Enter` | Enter edit mode for the selected cell |
| `Shift+Enter` | Run the current cell and select the next cell |
| `Ctrl+Enter` | Run the current cell without advancing |
| `Ctrl+S` | Save the current notebook |

Additional actions are available from the File, Edit, View, Run, Kernel, Settings, and Help menus.

## Build from source

### Requirements

- Rust stable toolchain and Cargo.
- Python 3.
- `jupyter_client` and `ipykernel` installed in the Python environment used to launch NotebookX.
- On Linux, the usual X11/Wayland and OpenGL development/runtime libraries required by `eframe`.

Clone the repository:

```bash
git clone https://github.com/rahul-0407/NotebookX.git
cd NotebookX
```

Activate the Python environment following the Linux or Windows instructions above, then run:

```bash
cargo fmt --check
cargo check --locked
cargo test --locked
python tests/jupyter_bridge_smoke.py
cargo run
```

Build an optimized executable:

```bash
cargo build --release --locked
```

The executable is written to `target/release/` for a native build. Cross-platform release artifacts are built separately by GitHub Actions.

## Troubleshooting

### The kernel does not start

This is usually an environment-discovery issue. Activate the same virtual environment where `jupyter_client` and `ipykernel` were installed, then launch NotebookX from that terminal.

Check that Python and Jupyter are visible:

**Linux**

```bash
source "$HOME/notebookx-python/bin/activate"
which python
which jupyter
python -c "import jupyter_client, ipykernel; print('Jupyter dependencies OK')"
python -c "from jupyter_client.kernelspec import KernelSpecManager; print('\\n'.join(KernelSpecManager().find_kernel_specs().keys()))"
```

**Windows PowerShell**

```powershell
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
Get-Command python
Get-Command jupyter
python -c "import jupyter_client, ipykernel; print('Jupyter dependencies OK')"
python -c "from jupyter_client.kernelspec import KernelSpecManager; print('\\n'.join(KernelSpecManager().find_kernel_specs().keys()))"
```

If the dependencies are missing, install them in the activated environment:

```bash
python -m pip install jupyter_client ipykernel
```

### The app opens, but Python code does not execute

1. Confirm the kernel status in NotebookX.
2. Start the kernel from the Kernel menu.
3. Confirm the environment check above succeeds in the terminal used to launch the app.
4. If it still fails, open a GitHub issue and include your operating system, Python version, and the full error message. Do not include passwords, tokens, or private notebook contents.

### The Linux executable does not open

Make sure it is executable:

```bash
chmod +x ./notebookx
./notebookx
```

If the system reports a missing shared library, inspect unresolved dependencies with:

```bash
ldd ./notebookx | grep "not found"
```

Install the missing runtime library using your distribution's package manager, then try again.

### A notebook or session does not restore as expected

Notebook files (`.ipynb`) and the application session are separate. The session remembers open tabs and unsaved content, but live Python kernel processes are restarted when NotebookX is reopened. Make sure notebook files are saved before moving or deleting their folders.

## Current limitations

NotebookX is a native Rust/egui notebook client inspired by Jupyter Notebook. It is **not** the full Jupyter Notebook 7 web application or JupyterLab.

Current limitations include:

- It does not host the Jupyter Server web application or load JupyterLab extensions.
- It does not currently provide the full JupyterLab terminal, debugger, widget manager, collaboration, or extension ecosystem.
- Python IntelliSense is explicitly requested from the cell interface; it is not yet a live completion popup on every keystroke.
- Python kernel processes are not kept alive across application restarts.
- Linux AppImage/DEB packages, a Windows installer, code signing, and clean-machine installer validation are not yet part of the current preview build.
- Supported notebook outputs and MIME types are a subset of the complete Jupyter display protocol.

## Contributing and feedback

Issues and pull requests are welcome. When reporting a problem, include:

- Operating system and version.
- NotebookX version or commit.
- Python version and how Python/Jupyter were installed.
- Steps to reproduce the problem.
- Relevant terminal output or screenshots, with private information removed.

Repository: [github.com/rahul-0407/NotebookX](https://github.com/rahul-0407/NotebookX)

## License

NotebookX is distributed under the [MIT License](https://github.com/rahul-0407/NotebookX/blob/main/LICENSE).
