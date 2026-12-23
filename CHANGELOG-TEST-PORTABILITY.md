# Test portability fix

- Updated the selected-interpreter capability test so it does not assume that the operating system's default Python has Jupyter installed globally.
- The test now verifies successful capability reporting when `jupyter_client` and `ipykernel` are installed, and verifies actionable installation diagnostics when either dependency is missing.
- This avoids requiring developers to modify system Python just to run `cargo test`.
- Applied identically to Linux and Windows source packages.
