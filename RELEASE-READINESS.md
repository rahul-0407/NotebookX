# NotebookX 0.3.0 — Release Readiness

## Included in this milestone
- Jupyter Notebook-inspired title/header, menu row, compact toolbar and notebook cell prompts.
- File, Edit, View, Run, Kernel, Settings and Help menus wired to existing actions.
- Code/Markdown/Raw cell type selection in the toolbar.
- Jupyter-style `In [ ]:` and `Out [ ]:` prompts with command/edit mode interactions.
- Workspace restoration, persistent themes/settings, kernel-backed completions and cross-platform notebook saving.
- Python interpreter selector in Settings with Browse, Test & Apply and Auto-detect.
- Persisted interpreter path with backward-compatible settings deserialization.
- Kernel bridge and Python kernel both use the selected interpreter, rather than trusting a kernelspec that may point to another Python.
- Cross-platform smoke test verifies that the running kernel's `sys.executable` matches the selected executable.

## Required release validation
- Run `cargo fmt --check`, `cargo check --locked` and `cargo test --locked` on Linux and Windows.
- Run `python tests/jupyter_bridge_smoke.py` with `jupyter_client` and `ipykernel` installed.
- In Settings, browse to a different Python environment, Test & Apply, close/reopen NotebookX, and verify the saved path remains selected.
- Test a selected Python environment that has `ipykernel` installed but whose default registered kernelspec points to another interpreter; verify `import sys; print(sys.executable)` shows the selected executable.
- Test the missing-package message and install the dependencies into the selected interpreter.
- Manually test menus, file operations, cell-type changes, command/edit mode, Shift+Enter, outputs and multi-tab operation.
- Verify workspace restoration, autosave, and Windows replacement-save behavior.
- Test the release executable on clean machines with Python/Jupyter dependencies installed.

## Known gaps vs the full Jupyter Notebook application
- This is a native egui implementation inspired by Jupyter Notebook 7, not a pixel-identical browser UI.
- It does not host the Jupyter Server web application, CodeMirror editor, JupyterLab extension system, debugger, real-time collaboration, terminal, widget manager or full MIME renderer.
- IntelliSense is requested explicitly from the cell UI; it is not yet a live caret popup.
- Kernel processes are restarted when the app is reopened.
- AppImage/MSI-style installers, signing and clean-machine installation tests remain release tasks.

A ZIP integrity check or Python bridge smoke test is not a substitute for compiling and running the Rust GUI on each target OS.
