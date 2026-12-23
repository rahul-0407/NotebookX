# Smoke test virtual-environment path fix

The Jupyter bridge smoke test now preserves `sys.executable` as an absolute path instead of resolving symlinks. On Linux, a virtual-environment Python executable may be a symlink to the system Python binary; resolving it discards the venv path and causes the kernel to start outside the environment where `ipykernel` is installed. The smoke test now compares normalized absolute invocation paths without resolving symlinks. The application interpreter detection already preserves the selected path.
