# NotebookX 0.3.0 — Release Readiness

## Release packages prepared by GitHub Actions
- Linux x64 portable archive: `NotebookX-linux-x64.tar.gz` (includes the per-user installer and uninstaller).
- Debian-family Linux package: `NotebookX-linux-x64.deb` (system package install; requires administrator privileges).
- Windows x64 portable/manual package: `NotebookX-windows-x64.zip`.
- Windows x64 per-user installer: `NotebookX-Setup-x64.exe` (Inno Setup, no administrator privileges required).
- `SHA256SUMS.txt` containing SHA-256 checksums for all release assets.

## Release package formats
- Linux: `NotebookX-linux-x64.tar.gz` (per-user installer) and `NotebookX-linux-x64.deb` (Debian package).
- Windows: `NotebookX-windows-x64.zip` (portable/manual installer) and `NotebookX-Setup-x64.exe` (per-user Inno Setup installer).
- `SHA256SUMS.txt` is generated from all release assets.
- A single tag-triggered release job publishes both platforms together.

## CI validation
- Separate Linux and Windows matrix builds.
- `cargo fmt --check`, `cargo check --locked`, and `cargo test --locked` on both platforms.
- Jupyter bridge smoke test using a real Jupyter kernel.
- Linux and Windows packages are uploaded as separate workflow artifacts.
- A single release job downloads both matrix artifacts and publishes every package to one versioned GitHub Release.
- Version tags must match the version in `Cargo.toml` (for example, `v0.3.0`).

## Before declaring a stable release
- Test the Linux portable installer and `.deb` package on a clean Kali/Debian-based machine.
- Test the Windows Setup executable and portable ZIP on a clean Windows 10/11 x64 machine.
- Verify Python interpreter selection, Jupyter kernel startup, notebook file associations, saving, multi-tab behaviour and uninstall.
- Verify `SHA256SUMS.txt` against downloaded assets.
- Confirm no user notebooks or settings are deleted by uninstallers.

## Known limitations
- Python itself is not bundled. First launch automatically provisions a per-user Jupyter environment from an installed Python 3.10+ interpreter; verify this flow on clean Windows and Linux machines. The first dependency install requires internet access.
- Linux release formats are `.tar.gz` and `.deb`; AppImage is not included in this release workflow.
- Windows installer is not code-signed yet; Windows SmartScreen may show an unknown-publisher warning.
- The UI is a native egui notebook client inspired by Jupyter Notebook, not the browser-based Jupyter Notebook frontend or its extension ecosystem.
- Actual clean-machine GUI testing is required; CI compilation and bridge tests do not guarantee every target desktop environment works.
