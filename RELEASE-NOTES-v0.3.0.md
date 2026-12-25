# NotebookX v0.3.0

The first public release of NotebookX, a native desktop Jupyter notebook client built with Rust and egui.

## Downloads

- **Linux x64:** `NotebookX-linux-x64.tar.gz`
- **Windows x64:** `NotebookX-windows-x64.zip`
- **Checksums:** `SHA256SUMS.txt`

These are portable packages. Extract the archive and launch the NotebookX executable inside. This release does not include a Debian package or a Windows Setup installer.

## Highlights

- Create, open, edit, and save Jupyter `.ipynb` notebooks.
- Execute Python code with real Jupyter kernels.
- Automatic first-run Python environment preparation when Python 3.10+ is installed.
- Multiple notebook tabs with independent kernel sessions.
- Markdown, image, Matplotlib, text, error, and rich HTML outputs.
- Workspace browser, autosave, session restoration, and keyboard shortcuts.
- Native Windows and Linux x64 builds from one Rust codebase.

## Python requirements

Python is not bundled. NotebookX prepares a private per-user environment and installs `jupyter_client` and `ipykernel` on first launch. An internet connection is required for the initial dependency setup.

## Known limitations

- Windows executable is not code-signed, so SmartScreen may display an unknown-publisher warning.
- Linux requires the desktop libraries used by the application (X11 or Wayland and OpenGL).
- NotebookX is a native egui notebook client inspired by Jupyter Notebook 7; it is not the full browser-based Jupyter Notebook or JupyterLab extension ecosystem.
