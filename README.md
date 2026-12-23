# NotebookX

A lightweight native Jupyter notebook desktop application built with Rust and egui. NotebookX is developed from one shared codebase and packaged separately for Linux and Windows.

> **Project status:** active development. The project builds on both target platforms in GitHub Actions, but a stable public release is not published yet. See [Release readiness](RELEASE-READINESS.md) for the remaining validation work.

## Downloads

After a versioned GitHub Release is published, use these direct downloads:

| Platform | Installer / package | Portable package |
|---|---|---|
| Linux x64 | [Debian package (.deb)](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-linux-x64.deb) | [Portable archive (.tar.gz)](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-linux-x64.tar.gz) |
| Windows x64 | [Setup installer (.exe)](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-Setup-x64.exe) | [Portable/manual ZIP](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-windows-x64.zip) |

All assets are attached to the same [GitHub Release](https://github.com/rahul-0407/NotebookX/releases/latest). Download checksums from `SHA256SUMS.txt` in the same release. These links become active after the first release is published. Until then, test builds are available from [GitHub Actions](https://github.com/rahul-0407/NotebookX/actions) and may expire.

Python is not bundled. On Windows, use **Settings → Python environment → Set up Python for NotebookX** (or the Start Menu setup shortcut) to create a dedicated environment and install `jupyter_client` and `ipykernel`. On Linux, install those packages into a Python environment and select it in Settings.

## Features

- Open, edit, create and save Jupyter `.ipynb` notebooks.
- Run Python code using real Jupyter kernels, with an independent kernel session for each notebook tab.
- Render text, errors, Markdown, images, Matplotlib output and rich HTML output.
- Work with multiple notebook tabs and a workspace file browser.
- Restore open tabs, active notebook, workspace folder, recent files and unsaved notebook content after restarting the app.
- Find and replace notebook text; manage, move, duplicate and delete cells.
- Use keyboard shortcuts, syntax highlighting and kernel-backed Python completions.
- Choose Dark, Light or Midnight themes and adjust editor font size and autosave interval.
- Select a Python interpreter in Settings and save that choice for future launches.

## Install the prebuilt Linux application

**Debian / Ubuntu / Kali (recommended):** download [`NotebookX-linux-x64.deb`](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-linux-x64.deb) from the latest GitHub Release and install it with:

```bash
sudo apt install ./NotebookX-linux-x64.deb
```

Launch **NotebookX** from your application menu. To remove the Debian package, run `sudo apt remove notebookx`. Your home-directory notebooks and NotebookX settings are not removed by package removal.

**Portable per-user installation:** download [`NotebookX-linux-x64.tar.gz`](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-linux-x64.tar.gz), extract it, then run:

```bash
chmod +x install.sh
./install.sh
```

This installs NotebookX under `~/.local/opt/notebookx/`, adds a `NotebookX` application-menu entry and installs a terminal wrapper at `~/.local/bin/notebookx`. It does not require `sudo`. If `~/.local/bin` is not on your `PATH`, the desktop-menu entry still works. Remove the per-user installation with `./uninstall.sh` from the extracted archive.

After either installation, open **NotebookX → Settings → Python environment**, select the Python environment containing `jupyter_client` and `ipykernel`, and choose **Test & Apply**. The selected interpreter is remembered, so you do not need to activate a virtual environment each time you launch NotebookX. The installer registers `.ipynb` as an available **Open With** option; it does not change your default notebook application.

## Install the prebuilt Windows application

**Recommended installer:** Download [`NotebookX-Setup-x64.exe`](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-Setup-x64.exe) from the latest GitHub Release and run it. The installer is per-user, does not require administrator access, creates a Start Menu shortcut and can create a Desktop shortcut. It registers **Open with NotebookX** for `.ipynb` files without changing your current default application.

**Portable/manual alternative:** Download [`NotebookX-windows-x64.zip`](https://github.com/rahul-0407/NotebookX/releases/latest/download/NotebookX-windows-x64.zip), extract it, open PowerShell in the extracted folder, then run:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\install.ps1
```

To uninstall the setup build, use **Windows Settings → Apps → Installed apps → NotebookX**. For the portable/manual package, use **Start Menu → NotebookX → Uninstall NotebookX**. Your notebooks and saved settings are preserved.

The installer includes the Python setup helper. Open **Settings → Python environment → Set up Python for NotebookX**, let it finish, then click **Auto-detect** and **Test & Apply**. The same helper is available from the Start Menu. See [README-WINDOWS.md](README-WINDOWS.md) for details.

## Python setup (required for code execution)

NotebookX needs Python 3.10 or newer (recommended), with `jupyter_client` and `ipykernel` installed in the interpreter you select. The application does not bundle Python.

### Linux

Create a dedicated environment and install the bridge/kernel packages once:

```bash
python3 -m venv ~/notebookx-python
source ~/notebookx-python/bin/activate
python -m pip install --upgrade pip
python -m pip install jupyter_client ipykernel
```

Open NotebookX, go to **Settings → Python environment**, click **Auto-detect** (or browse to `~/notebookx-python/bin/python`), and click **Test & Apply**. NotebookX saves the selected launcher path, including the virtual-environment `bin/python` path. After this one-time setup, you can run `cargo run` or open NotebookX from the desktop menu without first running `source ~/notebookx-python/bin/activate`. If you previously selected the system interpreter in an older build, click **Auto-detect** once to replace that saved selection. A separate `jupyter kernelspec install` command is not required; NotebookX starts the kernel directly with the selected interpreter.

### Windows

No terminal setup is required for the packaged app. Open **Settings → Python environment → Set up Python for NotebookX**. The included helper creates `%USERPROFILE%\notebookx-python` and installs `jupyter_client` and `ipykernel`. When it finishes, return to Settings, click **Auto-detect**, then **Test & Apply**. A separate kernelspec registration command is not required. For troubleshooting, see [README-WINDOWS.md](README-WINDOWS.md).

### Interpreter discovery and selection

Settings provides **Browse…**, **Test & Apply**, and **Auto-detect**. Auto-detection checks an active `VIRTUAL_ENV` or `CONDA_PREFIX`, the user's `notebookx-python` environment, project `.venv`/`venv` folders, and Python on `PATH` (plus the `py.exe` launcher on Windows). If you choose another interpreter, install `jupyter_client` and `ipykernel` into that exact environment. Settings reports missing dependencies.

The selected absolute interpreter path is stored in NotebookX's local workspace settings. Both the Jupyter bridge and the Python kernel are launched with that interpreter, even if an existing kernelspec points to a different Python. Changing interpreters affects newly started kernels; restart already-running notebook kernels to use the new interpreter.

## First use

1. Launch NotebookX.
2. On Windows, open **Settings → Python environment → Set up Python for NotebookX**. On Linux, select a Python environment with `jupyter_client` and `ipykernel` installed.
3. Click **Auto-detect**, then **Test & Apply**.
4. Create a notebook or open an existing `.ipynb` file.
5. Start the kernel and run a Python cell with `Shift+Enter`.

After selecting the interpreter once, you can launch NotebookX from its application binary without activating the virtual environment in a terminal.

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
cargo fmt --check
cargo check --locked
cargo test --locked
python tests/jupyter_bridge_smoke.py
cargo run
```

Build an optimized executable with:

```bash
cargo build --release --locked
```

The release binary is created under `target/release/` (the Windows executable has the `.exe` extension). Linux native build dependencies are listed in [`.github/workflows/build.yml`](.github/workflows/build.yml).

## Validation

GitHub Actions builds and tests Linux x64 and Windows x64 separately. The bridge smoke test starts a real Jupyter kernel, checks that it runs with the requested interpreter, executes Python, tests live namespace completions and shuts the kernel down. Local GUI testing on both operating systems is still required before a stable release.

## Scope and limitations

NotebookX is a native Rust/egui notebook client inspired by Jupyter Notebook 7. It is not a pixel-identical copy of the browser-based Jupyter Notebook application and does not currently host Jupyter Server or support the full JupyterLab extension ecosystem, terminal, debugger, real-time collaboration, or every MIME/widget renderer. Python IntelliSense is requested from the cell UI rather than shown as an automatic live popup at every keystroke.

## License

NotebookX is distributed under the MIT License. See [LICENSE](LICENSE).
