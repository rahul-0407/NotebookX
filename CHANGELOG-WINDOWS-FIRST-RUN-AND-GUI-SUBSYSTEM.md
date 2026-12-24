# Windows first-run setup and GUI subsystem

- Windows release builds use the GUI subsystem to avoid opening a separate console window.
- NotebookX now checks Python automatically at startup. When no ready Jupyter environment exists, it creates the per-user `notebookx-python` virtual environment and installs `jupyter_client` and `ipykernel` in the background.
- The selected managed interpreter is saved automatically and reused on future launches.
- Removed the separate PowerShell setup helper and manual Settings → Auto-detect → Test & Apply workflow from packaged installation instructions.
- Python 3.10+ itself must be installed; the initial Jupyter package installation requires internet access.
