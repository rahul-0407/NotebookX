"""Cross-platform smoke test for NotebookX's embedded Jupyter bridge.

Run with: python tests/jupyter_bridge_smoke.py
Requires: jupyter_client and ipykernel in the current Python environment.
"""

from __future__ import annotations

import json
import os
import re
import signal
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KERNEL_RS = ROOT / "src" / "kernel.rs"
BRIDGE_PATTERN = re.compile(r'const BRIDGE: &str = r#"\n(.*?)\n"#;', re.DOTALL)


def read_bridge() -> str:
    source = KERNEL_RS.read_text(encoding="utf-8")
    match = BRIDGE_PATTERN.search(source)
    if not match:
        raise RuntimeError("Could not locate embedded Jupyter bridge in src/kernel.rs")
    return match.group(1) + "\n"


def send(process: subprocess.Popen[str], request: dict[str, object]) -> dict[str, object]:
    assert process.stdin is not None
    assert process.stdout is not None
    process.stdin.write(json.dumps(request) + "\n")
    process.stdin.flush()
    line = process.stdout.readline()
    if not line:
        stderr = process.stderr.read() if process.stderr else ""
        raise RuntimeError(f"Jupyter bridge exited without a response: {stderr}")
    response = json.loads(line)
    if not isinstance(response, dict):
        raise RuntimeError(f"Unexpected bridge response: {response!r}")
    return response


def selected_python_launch_path() -> str:
    """Return the venv entry point, not sys.executable's resolved base path."""
    if sys.prefix != sys.base_prefix:
        if os.name == "nt":
            candidate = Path(sys.prefix) / "Scripts" / "python.exe"
        else:
            candidate = Path(sys.prefix) / "bin" / "python"
        if candidate.is_file():
            return os.path.abspath(candidate)
    return os.path.abspath(sys.executable)


def main() -> int:
    bridge = read_bridge()
    # Start the bridge through the same venv launcher used for the kernel.
    # sys.executable can point at the base interpreter on Unix even while
    # sys.prefix identifies the active virtual environment.
    selected_python = selected_python_launch_path()
    process = subprocess.Popen(
        [selected_python, "-u", "-c", bridge],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        bufsize=1,
        start_new_session=(os.name != "nt"),
        creationflags=(subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0),
    )
    try:
        started = send(
            process,
            {
                "command": "start",
                "kernel": "notebookx-selected-interpreter-smoke",
                "python_executable": selected_python,
            },
        )
        assert started.get("ok") is True, started

        executed = send(
            process,
            {
                "command": "execute",
                "code": "import sys, ipykernel_launcher\nnotebookx_bridge_probe = 42\nprint(notebookx_bridge_probe)\nprint('PYTHON_EXE=' + sys.executable)\nprint('PYTHON_PREFIX=' + sys.prefix)",
            },
        )
        assert executed.get("ok") is True, executed
        outputs = executed.get("outputs", [])
        assert isinstance(outputs, list), executed
        stream_text = "\n".join(
            item.get("text", "")
            for item in outputs
            if isinstance(item, dict) and item.get("output_type") == "stream"
        )
        assert "42" in stream_text, executed
        python_line = next((line.strip() for line in stream_text.splitlines() if line.startswith("PYTHON_EXE=")), "")
        actual_python = python_line.partition("=")[2]
        assert actual_python, executed
        prefix_line = next((line.strip() for line in stream_text.splitlines() if line.startswith("PYTHON_PREFIX=")), "")
        actual_prefix = prefix_line.partition("=")[2]
        # sys.prefix in the parent test process is the selected environment
        # prefix for both venvs and base Python installations on all platforms.
        expected_prefix = sys.prefix
        assert os.path.normcase(os.path.abspath(actual_prefix)) == os.path.normcase(os.path.abspath(expected_prefix)), (
            f"Kernel used prefix {actual_prefix!r}, expected selected environment {expected_prefix!r}; executable={actual_python!r}"
        )

        completion = send(
            process,
            {
                "command": "complete",
                "code": "notebookx_bridge_pro",
                "cursor_pos": len("notebookx_bridge_pro"),
            },
        )
        assert completion.get("ok") is True, completion
        matches = completion.get("matches", [])
        assert "notebookx_bridge_probe" in matches, completion
        assert isinstance(completion.get("signatures", {}), dict), completion

        imported = send(
            process,
            {"command": "execute", "code": "import math"},
        )
        assert imported.get("ok") is True, imported
        module_completion = send(
            process,
            {"command": "complete", "code": "math.sq", "cursor_pos": len("math.sq")},
        )
        assert "sqrt" in module_completion.get("matches", []), module_completion

        # Character offsets must remain correct when non-ASCII text precedes the token.
        unicode_code = "label = 'λ'; math.sq"
        unicode_completion = send(
            process,
            {"command": "complete", "code": unicode_code, "cursor_pos": len(unicode_code)},
        )
        assert "sqrt" in unicode_completion.get("matches", []), unicode_completion
        assert unicode_completion.get("cursor_end", 0) == len(unicode_code), unicode_completion

        failed_cell = send(process, {"command": "execute", "code": "1 / 0"})
        assert failed_cell.get("ok") is True, failed_cell
        assert any(
            item.get("output_type") == "error"
            for item in failed_cell.get("outputs", [])
            if isinstance(item, dict)
        ), failed_cell

        builtin = send(
            process,
            {"command": "complete", "code": "pri", "cursor_pos": 3},
        )
        assert builtin.get("ok") is True, builtin
        assert "print" in builtin.get("matches", []), builtin

        # Shutdown is intentionally tested without consuming its acknowledgement,
        # matching the Rust client's non-blocking shutdown path.
        assert process.stdin is not None
        process.stdin.write(json.dumps({"command": "shutdown"}) + "\n")
        process.stdin.flush()
        process.wait(timeout=10)
        assert process.returncode == 0, process.returncode
        print("Jupyter bridge smoke test passed: selected interpreter, start, execute, error output, namespace/module/built-in completion, Unicode offsets, shutdown")
        return 0
    finally:
        if process.poll() is None:
            # Ask the bridge to shut down its managed kernel before terminating
            # it. This prevents orphaned Python kernels when an assertion fails.
            try:
                if process.stdin is not None:
                    process.stdin.write(json.dumps({"command": "shutdown"}) + "\n")
                    process.stdin.flush()
                process.wait(timeout=15)
            except Exception:
                if process.poll() is None:
                    try:
                        if os.name == "nt":
                            subprocess.run(
                                ["taskkill", "/PID", str(process.pid), "/T", "/F"],
                                stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL,
                                check=False,
                            )
                        else:
                            os.killpg(process.pid, signal.SIGTERM)
                    except (OSError, ProcessLookupError):
                        pass
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait(timeout=5)


if __name__ == "__main__":
    raise SystemExit(main())
