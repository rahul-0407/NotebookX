# NotebookX

A lightweight native Jupyter notebook desktop application built with Rust and egui. NotebookX is developed from one shared codebase and packaged separately for Linux and Windows.

> **Project status:** active development. The project builds on both target platforms in GitHub Actions, but a stable public release is not published yet. See [Release readiness](RELEASE-READINESS.md) for the remaining validation work.

## Downloads

Permanent Linux and Windows downloads will be attached separately to [GitHub Releases](https://github.com/rahul-0407/NotebookX/releases). Until a release is published, the latest CI packages can be downloaded from a successful run in [GitHub Actions](https://github.com/rahul-0407/NotebookX/actions). Actions artifacts are temporary and expire after the workflow's retention period; they are not permanent release links.

| Platform | Package produced by CI |
|---|---|
| Linux x64 | `notebookx-linux-x64.tar.gz` |
| Windows x64 | `notebookx-windows-x64.zip` |

The Linux and Windows packages are separate downloads. NotebookX currently uses the system's Python installation; Python is not bundled inside the application package.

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

1. Open the successful Linux build in [GitHub Actions](https://github.com/rahul-0407/NotebookX/actions) and download `notebookx-linux-x64` from the **Artifacts** section. For a permanent download, use the Linux asset attached to a published [GitHub Release](https://github.com/rahul-0407/NotebookX/releases).
2. Extract the archive. In a terminal, change into the extracted folder.
3. Run the per-user installer:

```bash
chmod +x install.sh
./install.sh
```

The installer places the application under `~/.local/opt/notebookx/`, adds a `NotebookX` application-menu entry, and installs a terminal wrapper at `~/.local/bin/notebookx`. It does not require `sudo`. If `~/.local/bin` is not on your `PATH`, the desktop-menu entry still works; reopen your terminal or add that directory to `PATH` to use the `notebookx` command.

After installation, open **NotebookX → Settings → Python environment**, select the Python environment containing `jupyter_client` and `ipykernel`, and choose **Test & Apply**. The interpreter path is saved, so you can open NotebookX from the application menu without activating a terminal environment first.

To remove the application, run `./uninstall.sh` from the extracted archive. This removes the installed application and its launchers but preserves your notebooks and `~/.config/notebookx/` settings. The installer registers `.ipynb` as an available **Open With** option; it does not change your default notebook application.

## Install the prebuilt Windows application

1. Download `notebookx-windows-x64` from the successful Windows workflow's **Artifacts** section, or download the Windows asset from a published [GitHub Release](https://github.com/rahul-0407/NotebookX/releases).
2. Extract the ZIP archive.
3. Right-click the extracted folder, open it in PowerShell, and run:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\install.ps1
```

The per-user installer places NotebookX under `%LOCALAPPDATA%\Programs\NotebookX`, creates Start Menu and Desktop shortcuts, and adds **Open with NotebookX** for `.ipynb` files without changing your existing default application. Administrator access is not required. To uninstall, use **Start Menu → NotebookX → Uninstall NotebookX** or run `uninstall.ps1` from the extracted archive. Your notebooks and `%APPDATA%\NotebookX\` settings are preserved.

Configure the Python interpreter once in **Settings → Python environment**. See [README-WINDOWS.md](README-WINDOWS.md) for Windows-specific Python setup and troubleshooting.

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

Open NotebookX, go to **Settings → Python environment**, browse to `~/notebookx-python/bin/python`, and click **Test & Apply**. NotebookX saves the selected executable. You do not need to activate the virtual environment every time you launch the app. A separate `jupyter kernelspec install` command is not required; NotebookX starts the kernel directly with the selected interpreter.

### Windows

In PowerShell, create and prepare an environment:

```powershell
py -3 -m venv "$env:USERPROFILE\notebookx-python"
& "$env:USERPROFILE\notebookx-python\Scripts\Activate.ps1"
python -m pip install --upgrade pip
python -m pip install jupyter_client ipykernel
```

In **Settings → Python environment**, browse to `%USERPROFILE%\notebookx-python\Scripts\python.exe` and click **Test & Apply**. A separate kernelspec registration command is not required. For full Windows-specific setup and troubleshooting, see [README-WINDOWS.md](README-WINDOWS.md).

### Interpreter discovery and selection

Settings provides **Browse…**, **Test & Apply**, and **Auto-detect**. Auto-detection checks an active `VIRTUAL_ENV` or `CONDA_PREFIX`, the user's `notebookx-python` environment, project `.venv`/`venv` folders, and Python on `PATH` (plus the `py.exe` launcher on Windows). If you choose another interpreter, install `jupyter_client` and `ipykernel` into that exact environment. Settings reports missing dependencies.

The selected absolute interpreter path is stored in NotebookX's local workspace settings. Both the Jupyter bridge and the Python kernel are launched with that interpreter, even if an existing kernelspec points to a different Python. Changing interpreters affects newly started kernels; restart already-running notebook kernels to use the new interpreter.

## First use

1. Install Python and the Jupyter bridge packages as described above.
2. Launch NotebookX.
3. Open **Settings → Python environment**, select and test the interpreter.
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
