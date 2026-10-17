#!/bin/sh
# Installs Asciitect for the current user only: no root, nothing outside $HOME.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
apps="$data/applications"
icons="$data/icons/hicolor"
mime="$data/mime"
mkdir -p "$bin" "$apps" "$mime/packages"
# The program path as one quoted Exec= argument, so a home folder with a space or a quote
# still launches. The Desktop Entry rules unescape the line once, then the quoted argument:
# \ becomes four backslashes, " ` $ take two, and % doubles.
exec_bin=$(printf '%s' "$bin/asciitect" | sed -e 's/\\/\\\\\\\\/g' -e 's/["`$]/\\\\&/g' -e 's/%/%%/g')
exec_bin="\"$exec_bin\""
install -m 755 "$here/asciitect" "$bin/asciitect"
for size in 16 24 32 48 256; do
    mkdir -p "$icons/${size}x${size}/apps"
    install -m 644 "$here/icons/asciitect-$size.png" "$icons/${size}x${size}/apps/asciitect.png"
done
cat > "$apps/asciitect.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Asciitect
GenericName=ASCII art editor
Comment=Draw and animate ASCII art
Exec=$exec_bin %f
Icon=asciitect
Terminal=false
Categories=Graphics;2DGraphics;RasterGraphics;
MimeType=application/x-asciitect;
StartupWMClass=asciitect
EOF
# The .asciitect file type: a kind of text file (the drawing is plain text) that the desktop
# opens in Asciitect on a double-click.
cat > "$mime/packages/asciitect.xml" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-asciitect">
    <comment>Asciitect drawing</comment>
    <sub-class-of type="text/plain"/>
    <icon name="asciitect"/>
    <glob pattern="*.asciitect"/>
  </mime-type>
</mime-info>
EOF
# The desktop reads both through caches; one without these tools has no such cache.
if command -v update-mime-database >/dev/null 2>&1; then
    update-mime-database "$mime" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps" >/dev/null 2>&1 || true
fi
echo "Asciitect installed:"
echo "  program     $bin/asciitect"
echo "  menu entry  $apps/asciitect.desktop"
echo "  file type   $mime/packages/asciitect.xml (.asciitect files open in Asciitect)"
echo "  icons       $icons/<size>x<size>/apps/asciitect.png"
case ":$PATH:" in
    *":$bin:"*) ;;
    *) echo "Note: $bin is not in your PATH. Start Asciitect from the applications menu, or run $bin/asciitect." ;;
esac
