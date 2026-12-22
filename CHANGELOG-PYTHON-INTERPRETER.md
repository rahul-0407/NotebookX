# Python Interpreter Selection

- Added a Python executable selector to NotebookX Settings, with Browse, Test & Apply, and Auto-detect actions.
- Persisted the selected absolute interpreter path in the existing workspace settings file while keeping older session files compatible.
- Added discovery for the active virtual/Conda environment, `~/notebookx-python`, project `.venv`/`venv`, and Python on PATH (plus the Windows Python launcher).
- Probe the chosen interpreter directly for Python version, `jupyter_client`, `ipykernel`, and kernelspecs without relying on a `jupyter` command being present on PATH.
- Launch both the Jupyter bridge and Python kernel with the selected interpreter.
- Extended the real-kernel smoke test to verify the running kernel's `sys.executable` matches the requested interpreter, including when the registered kernelspec name is not installed.
- Documented setup and interpreter selection for Linux and Windows.
