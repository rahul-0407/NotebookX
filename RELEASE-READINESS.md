# NotebookX 0.3.0 — Release checklist

## Published assets

The v0.3.0 workflow publishes the two tested portable x64 builds and a SHA-256 manifest in one GitHub Release:

- `NotebookX-linux-x64.tar.gz` — Linux x64 portable archive.
- `NotebookX-windows-x64.zip` — Windows x64 portable archive.
- `SHA256SUMS.txt` — SHA-256 checksums for both archives.

The archives contain the application binary and platform README. They are portable packages, not native installers. This release does not include a Debian `.deb`, Windows Setup executable, desktop shortcut creator, or file-association installer. Those are possible follow-up packaging improvements and are not advertised as current downloads.

## CI validation

- Separate Linux and Windows x64 matrix builds.
- `cargo check --locked` and `cargo test --locked` on both platforms.
- Jupyter bridge smoke test using a real Jupyter kernel.
- Both build artifacts are uploaded independently.
- A single tag-triggered release job waits for both builds, downloads both artifacts, creates checksums, and publishes one GitHub Release.
- Version tags must match the version in `Cargo.toml` (for example, `v0.3.0`).

## Manual validation

The maintainer has tested the app's normal launch and notebook/kernel workflow on Linux and Windows. The Windows automatic Python preparation flow and no-console release launch have also been checked.

## Known limitations

- Python itself is not bundled. First launch provisions a per-user Jupyter environment from an installed Python 3.10+ interpreter; the initial package installation needs an internet connection.
- On Windows, NotebookX attempts a per-user Python installation through `winget` if no suitable Python is detected. This depends on Windows Package Manager being available and permitted by policy.
- Linux x64 desktop libraries are required; exact package names vary by distribution.
- Windows executable is not code-signed; SmartScreen may display an unknown-publisher warning.
- Native Debian and Windows Setup installers are not included in v0.3.0.
- NotebookX is a native egui notebook client inspired by Jupyter Notebook, not the browser-based Jupyter Notebook frontend or its full extension ecosystem.
