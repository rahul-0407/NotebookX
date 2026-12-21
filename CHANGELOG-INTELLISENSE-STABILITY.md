# Advanced IntelliSense and Stability Update

## Added
- Kernel-backed Python completion using Jupyter's `complete_request` protocol.
- Completion candidates from the active Python namespace, including values created in prior cells and imported modules.
- Function-signature tooltips when the active kernel provides Jupyter experimental completion metadata.
- Character-index to UTF-8 byte-index conversion for safe completion replacement with non-ASCII source text.
- A cross-platform Jupyter bridge smoke test, run in CI on Linux and Windows.

## Reliability improvements
- Notebook writes now use a same-directory temporary file and a rollback path for replacing existing files on Windows.
- Autosave uses the same safe notebook writer as manual Save.
- Python kernelspec selection prefers a Python-language kernel instead of the first alphabetically listed kernel.
- Windows Python detection can fall back to the Python launcher (`py.exe -3`) and resolve its actual interpreter path.
- Windows Jupyter detection can run `python -m jupyter` when the Scripts directory is not on PATH.
- Kernel shutdown requests no longer wait indefinitely for a bridge JSON response.
- Executing a stale/non-code cell is rejected without indexing panic.

## Validation
- `tests/jupyter_bridge_smoke.py` was run locally with Python 3.13.5, jupyter_client 8.8.0, and ipykernel 7.2.0.
- Rust compilation and Cargo tests still require the Rust toolchain or the included GitHub Actions build matrix.
