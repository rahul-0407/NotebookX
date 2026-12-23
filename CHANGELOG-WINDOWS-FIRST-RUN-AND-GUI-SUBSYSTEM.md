# Windows first-run and GUI subsystem fixes

- Release builds now use the Windows GUI subsystem, so launching NotebookX from the Start Menu or Desktop does not open a separate Command Prompt window. Debug builds may still use the developer terminal.
- Added a Windows Python setup helper that creates `%USERPROFILE%\notebookx-python` and installs `jupyter_client` and `ipykernel`.
- Added a Settings shortcut to launch the helper and a Start Menu setup shortcut.
- Added a CI check that verifies the release PE executable uses the GUI subsystem.
