# Desktop launcher update

This update adds per-user desktop installation for both operating systems.

## Linux

- `install.sh` installs the executable under `~/.local/opt/notebookx/0.3.0/`.
- Installs a shell wrapper at `~/.local/bin/notebookx`.
- Adds an application-menu `.desktop` entry and a Desktop shortcut when a Desktop directory is available.
- Registers `.ipynb` as an available **Open With** MIME type without changing the default application.
- `uninstall.sh` removes installed application files and launchers while preserving notebooks and workspace settings.

## Windows

- `install.ps1` installs per-user under `%LOCALAPPDATA%\Programs\NotebookX`.
- Creates Start Menu and Desktop shortcuts.
- Adds an **Open with NotebookX** entry for `.ipynb` without replacing the current default application.
- Registers an uninstall entry in the current user's installed-app list.
- `uninstall.ps1` removes the application and shortcuts while preserving notebooks and `%APPDATA%\NotebookX` settings.

## Notebook file opening

The application accepts `.ipynb` paths as command-line arguments. The Linux desktop entry and Windows Open With registration pass the selected notebook file to NotebookX at launch.

## Python environment

The launchers start the application directly. NotebookX loads the previously selected absolute Python interpreter from its per-user settings, so users do not need to activate the virtual environment in the launcher process. The first launch still requires selecting an interpreter with `jupyter_client` and `ipykernel` installed in **Settings → Python environment**.
