# Virtual-environment interpreter path fix

- Preserve the exact selected Python launcher path instead of replacing it with `sys.executable`.
- Keep Unix virtual-environment `bin/python` symlinks intact when probing, starting the bridge, and launching the kernel.
- Make relative selected interpreter paths absolute without resolving symlinks.
- Add a regression test that probes a symlinked Python launcher and verifies that the selected path is retained.
- Update the Jupyter bridge smoke test to derive the venv launcher from `sys.prefix`, start the bridge through that launcher, and verify the kernel's active environment prefix. This covers Linux distributions where `sys.executable` reports the base interpreter path.

- Make Settings → Python environment → Auto-detect persist the detected launcher path, so an earlier incorrect system-Python selection can be replaced once and remembered.
