#!/usr/bin/env bash
set -Eeuo pipefail

VERSION="0.3.0"
SOURCE_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
BIN_SOURCE="${SOURCE_DIR}/notebookx"
ICON_SOURCE="${SOURCE_DIR}/notebookx.svg"
MIME_SOURCE="${SOURCE_DIR}/notebookx-mime.xml"

if [[ ! -f "$BIN_SOURCE" ]]; then
  echo "Error: notebookx binary was not found beside install.sh." >&2
  echo "Extract the complete NotebookX Linux archive before installing." >&2
  exit 1
fi
if [[ ! -f "$ICON_SOURCE" || ! -f "$MIME_SOURCE" ]]; then
  echo "Error: installer assets are missing. Re-download and extract the full archive." >&2
  exit 1
fi

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_HOME="${HOME}/.local/bin"
APP_HOME="${HOME}/.local/opt/notebookx"
APP_DIR="${APP_HOME}/${VERSION}"
APPS_DIR="${DATA_HOME}/applications"
ICON_DIR="${DATA_HOME}/icons/hicolor/scalable/apps"
MIME_DIR="${DATA_HOME}/mime/packages"

mkdir -p "$BIN_HOME" "$APP_DIR" "$APPS_DIR" "$ICON_DIR" "$MIME_DIR"
install -m 0755 "$BIN_SOURCE" "$APP_DIR/notebookx"
install -m 0644 "$ICON_SOURCE" "$ICON_DIR/notebookx.svg"
install -m 0644 "$MIME_SOURCE" "$MIME_DIR/notebookx.xml"

cat > "$BIN_HOME/notebookx" <<EOF
#!/usr/bin/env sh
APP_BIN="\$HOME/.local/opt/notebookx/${VERSION}/notebookx"
if [ ! -x "\$APP_BIN" ]; then
  echo "NotebookX is not installed at \$APP_BIN" >&2
  exit 127
fi
exec "\$APP_BIN" "\$@"
EOF
chmod 0755 "$BIN_HOME/notebookx"

# Desktop Entry Exec arguments must quote the absolute executable path.
ESCAPED_BIN="$(printf '%s' "$BIN_HOME/notebookx" | sed 's/\\/\\\\/g; s/"/\\"/g')"
cat > "$APPS_DIR/notebookx.desktop" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=NotebookX
GenericName=Jupyter Notebook Editor
Comment=Native desktop application for Jupyter notebooks
Exec="${ESCAPED_BIN}" %F
TryExec="${ESCAPED_BIN}"
Icon=notebookx
Terminal=false
StartupNotify=true
Categories=Development;Education;Science;IDE;
Keywords=Python;Jupyter;Notebook;Data Science;
MimeType=application/x-ipynb+json;
EOF

if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database "$DATA_HOME/mime" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
fi

# Add a Desktop shortcut when the user's desktop directory exists.
DESKTOP_DIR="${XDG_DESKTOP_DIR:-}"
if [[ -z "$DESKTOP_DIR" ]] && command -v xdg-user-dir >/dev/null 2>&1; then
  DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
fi
if [[ -z "$DESKTOP_DIR" && -d "$HOME/Desktop" ]]; then
  DESKTOP_DIR="$HOME/Desktop"
fi
if [[ -n "$DESKTOP_DIR" && -d "$DESKTOP_DIR" ]]; then
  cp "$APPS_DIR/notebookx.desktop" "$DESKTOP_DIR/NotebookX.desktop"
  chmod 0755 "$DESKTOP_DIR/NotebookX.desktop"
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1 && [[ -d "$DATA_HOME/icons/hicolor" ]]; then
  gtk-update-icon-cache -f -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true
fi

cat <<EOF
NotebookX ${VERSION} was installed for the current user.

Application menu: NotebookX
Executable:       ${BIN_HOME}/notebookx
Desktop entry:    ${APPS_DIR}/notebookx.desktop

Python setup:
  Open NotebookX > Settings > Python environment.
  Select the Python environment containing jupyter_client and ipykernel,
  then choose Test & Apply. The choice is remembered across launches.

No administrator privileges were required. Your notebooks and settings are not
stored inside the application folder and are not removed by the uninstaller.
EOF

case ":${PATH}:" in
  *":${BIN_HOME}:"*) ;;
  *) echo "Note: add ${BIN_HOME} to PATH to run 'notebookx' from a terminal." ;;
esac
