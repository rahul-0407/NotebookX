# NotebookX

A lightweight native Jupyter notebook desktop application built with Rust and egui. NotebookX uses one shared codebase and provides separate Linux and Windows x64 builds.

> **Public release:** NotebookX v0.3.0. This first release provides portable downloads for Linux and Windows. Native installers will be considered for a later release.

## Downloads

Download the latest version from the [GitHub Releases page](https://github.com/rahul-0407/NotebookX/releases/latest).

| Platform | Download | How to launch |
|---|---|---|
| Linux x64 | [NotebookX-linux-x64.tar.gz](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-linux-x64.tar.gz) | Extract, then run `./notebookx` |
| Windows x64 | [NotebookX-windows-x64.zip](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-windows-x64.zip) | Extract, then double-click `NotebookX.exe` |
| Checksums | [SHA256SUMS.txt](https://github.com/rahul-0407/NotebookX/releases/latest/download/SHA256SUMS.txt) | Verify downloaded archives |

These are portable archives, not system installers. This release does not include a Debian package, Windows Setup wizard, desktop shortcut creator, or file-association installer.

## Features

- Open, edit, create and save Jupyter `.ipynb` notebooks.
- Run Python code using real Jupyter kernels, with an independent kernel session for each notebook tab.
- Render text, errors, Markdown, images, Matplotlib output and rich HTML output.
- Work with multiple notebook tabs and a workspace file browser.
- Restore open tabs, active notebook, workspace folder, recent files and unsaved notebook content after restarting the app.
- Find and replace notebook text; manage, move, duplicate and delete cells.
- Use keyboard shortcuts, syntax highlighting and kernel-backed Python completions.
- Choose Dark, Light or Midnight themes and adjust editor font size and autosave interval.
- Optionally select another Python interpreter in Settings.

## Windows

1. Download `NotebookX-windows-x64.zip` from the Releases page.
2. Extract the ZIP to a folder.
3. Double-click `NotebookX.exe`.

The release executable uses the Windows GUI subsystem and should not open a separate Command Prompt window. Windows may show a SmartScreen unknown-publisher warning because the application is not code-signed.

## Linux

1. Download `NotebookX-linux-x64.tar.gz` from the Releases page.
2. Extract the archive.
3. Open a terminal in the extracted folder and run:

```bash
chmod +x notebookx
./notebookx
```

The Linux x64 build requires the standard desktop libraries used by eframe/egui (X11 or Wayland, OpenGL, and their system dependencies). Package names vary by distribution.

## Automatic Python setup

Python itself is not bundled. NotebookX needs Python 3.10 or newer and an internet connection for first-time dependency setup.

1. On launch, NotebookX checks the saved interpreter and common Python locations.
2. If a usable interpreter already has `jupyter_client` and `ipykernel`, NotebookX uses it.
3. Otherwise, NotebookX creates a private environment at `~/notebookx-python` (Windows: `%USERPROFILE%\\notebookx-python`) and installs the two Jupyter packages in the background.
4. NotebookX saves the managed interpreter path and reuses it on later launches.

NotebookX does not modify an existing system Python installation. On Windows, if Python is missing and `winget` is available, NotebookX attempts a silent per-user Python installation. On Linux, Python 3.10+ must be installed through the distribution's package manager. Advanced interpreter selection remains available in **Settings → Python environment**, but is not required for normal first use.

## First use

1. Launch NotebookX.
2. Allow automatic Python preparation to finish if it is needed.
3. Create a notebook or open an existing `.ipynb` file.
4. Start the kernel and run a Python cell with `Shift+Enter`.

On later launches, the managed environment is reused.


<div align="center">
  <img
    src="docs/assets/notebookx-main.png"
    alt="NotebookX desktop interface"
    width="900"
  />
</div>

## Keyboard shortcuts

| Action | Shortcut |
|---|---|
| Save notebook | `Ctrl+S` |
| Open notebook | `Ctrl+O` |
| Run cell and select next | `Shift+Enter` |
| Run selected cell | `Ctrl+Enter` |
| Enter command mode | `Esc` |
| Enter edit mode | `Enter` |
| Duplicate cell | `Ctrl+Shift+D` |
| Move selected cell | `Ctrl+Alt+↑` / `Ctrl+Alt+↓` |
| Open shortcuts guide | `F1` |

## Build from source

Install the Rust stable toolchain and the native build dependencies for your operating system. Then, from the repository root:

```bash
cargo check --locked
cargo test --locked
python tests/jupyter_bridge_smoke.py
cargo run
```

Build an optimized executable with `cargo build --release --locked`.

## Scope and limitations

NotebookX is a native Rust/egui notebook client inspired by Jupyter Notebook 7. It is not a pixel-identical copy of the browser-based Jupyter Notebook application and does not currently host Jupyter Server or support the full JupyterLab extension ecosystem, terminal, debugger, real-time collaboration, or every MIME/widget renderer.

## License

NotebookX is distributed under the MIT License. See [LICENSE](LICENSE).
