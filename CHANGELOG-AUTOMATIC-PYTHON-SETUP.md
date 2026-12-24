# Automatic first-run Python setup

- NotebookX checks the saved/detected Python interpreter during application startup.
- When no interpreter with both `jupyter_client` and `ipykernel` is ready, NotebookX creates the per-user `notebookx-python` virtual environment, installs the two dependencies, and verifies the result in a background thread.
- The managed interpreter path is persisted automatically and reused on later launches.
- Kernel start requests now explain that setup is in progress instead of failing immediately with a missing-package error.
- Python provisioning and kernel bridge subprocesses are hidden on Windows release builds.
- Removed the separate PowerShell helper and manual setup shortcut from packaged Windows installation.
- Python 3.10+ must still be installed; installing the Jupyter packages requires internet access on first setup.
