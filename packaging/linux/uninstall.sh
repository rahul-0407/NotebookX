#!/usr/bin/env bash
set -Eeuo pipefail
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/notebookx"
rm -f "$DATA_HOME/applications/notebookx.desktop"
DESKTOP_DIR="${XDG_DESKTOP_DIR:-}"
if [[ -z "$DESKTOP_DIR" ]] && command -v xdg-user-dir >/dev/null 2>&1; then
  DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
fi
if [[ -z "$DESKTOP_DIR" && -d "$HOME/Desktop" ]]; then
  DESKTOP_DIR="$HOME/Desktop"
fi
if [[ -n "$DESKTOP_DIR" ]]; then
  rm -f "$DESKTOP_DIR/NotebookX.desktop"
fi
rm -f "$DATA_HOME/icons/hicolor/scalable/apps/notebookx.svg"
rm -f "$DATA_HOME/mime/packages/notebookx.xml"
rm -rf "$HOME/.local/opt/notebookx"
if command -v update-mime-database >/dev/null 2>&1; then
  update-mime-database "$DATA_HOME/mime" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$DATA_HOME/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1 && [[ -d "$DATA_HOME/icons/hicolor" ]]; then
  gtk-update-icon-cache -f -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true
fi
cat <<'EOF'
NotebookX application files and launchers have been removed.
Your notebooks, workspace files, and saved settings were left untouched.
EOF
