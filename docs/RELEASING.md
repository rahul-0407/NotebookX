# Publishing a NotebookX release

NotebookX builds Linux and Windows packages independently from the same shared Rust source. Do not upload the platform ZIP source archives as release binaries. GitHub Actions creates end-user packages on tagged builds.

## Packages

- Linux x64: `NotebookX-linux-x64.tar.gz` (portable archive with per-user installer), `NotebookX-linux-x64.deb` (Debian package).
- Windows x64: `NotebookX-windows-x64.zip` (portable/manual package), `NotebookX-Setup-x64.exe` (per-user Inno Setup installer).
- `SHA256SUMS.txt`: checksums for all release assets.

## Release steps

1. Make sure `Cargo.toml` version and the installer metadata are aligned.
2. Push the reviewed code to `main` and wait for both Linux and Windows jobs to pass.
3. Test the Linux portable archive and Debian package on a clean Debian/Kali/Ubuntu x64 machine.
4. Test the Windows setup executable and ZIP on a clean Windows 10/11 x64 machine.
5. Create and push a matching version tag, e.g. `git tag v0.3.0 && git push origin v0.3.0`. The workflow rejects a tag that does not match `Cargo.toml`.
6. Wait for the single release job to collect both platform artifacts, generate checksums and publish them together.
7. Verify every asset and checksum on the GitHub Releases page before announcing the release.

## Important

- Python itself is not bundled. NotebookX automatically creates a per-user environment and installs `jupyter_client` and `ipykernel` when an installed Python 3.10+ interpreter is available. The first dependency setup requires internet access.
- Linux builds target x86_64 Debian/Ubuntu-family systems. The `.deb` requires `apt` and administrator privileges; the `.tar.gz` includes a per-user installer.
- The Windows setup is per-user and currently unsigned. Windows SmartScreen may warn users until a trusted code-signing certificate is used.
- AppImage, RPM and ARM64 packages are not part of this milestone.
- CI success verifies compilation and automated tests but does not replace clean-machine GUI and installer testing.
