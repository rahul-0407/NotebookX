"""Assert a release Windows executable uses the GUI subsystem, not Console."""

from __future__ import annotations

import struct
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: check_windows_gui_subsystem.py path\\to\\NotebookX.exe")
    executable = Path(sys.argv[1])
    data = executable.read_bytes()
    if data[:2] != b"MZ":
        raise SystemExit(f"{executable} is not a PE executable (missing MZ header)")
    pe_offset = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe_offset : pe_offset + 4] != b"PE\0\0":
        raise SystemExit("Invalid PE signature")
    optional_header = pe_offset + 24
    magic = struct.unpack_from("<H", data, optional_header)[0]
    if magic not in (0x10B, 0x20B):
        raise SystemExit(f"Unsupported PE optional header magic: {magic:#x}")
    subsystem = struct.unpack_from("<H", data, optional_header + 68)[0]
    if subsystem != 2:
        raise SystemExit(
            f"Expected Windows GUI subsystem (2), got {subsystem}. "
            "The release executable may open a console window."
        )
    print(f"Windows GUI subsystem verified: {executable}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
