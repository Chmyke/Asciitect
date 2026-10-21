#!/bin/sh
# Removes what install.sh added; your drawings and Asciitect's own data folder are kept.
set -eu
data="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/asciitect" "$data/applications/asciitect.desktop" "$data/mime/packages/asciitect.xml"
for size in 16 24 32 48 256; do rm -f "$data/icons/hicolor/${size}x${size}/apps/asciitect.png"; done
# The desktop reads the file type and the menu entry through caches that still list them.
if command -v update-mime-database >/dev/null 2>&1 && [ -d "$data/mime" ]; then
    update-mime-database "$data/mime" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1 && [ -d "$data/applications" ]; then
    update-desktop-database "$data/applications" >/dev/null 2>&1 || true
fi
echo "Asciitect removed."
echo "Your drawings, and Asciitect's settings, font library and backups in $data/asciitect, are kept: delete that folder to remove them."
