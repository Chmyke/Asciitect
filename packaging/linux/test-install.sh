#!/bin/sh
# Tries a release archive of the Linux program the way a user would, inside a throwaway home:
# lists it, unpacks it, reads the program with readelf, runs install.sh, asks the desktop what
# it now knows (gio), runs uninstall.sh and checks what is left. Every failure prints
# "FAIL <what is wrong>" and exits 1; success ends with "PACKAGE <arch> PASS".
# It runs on the Raspberry Pi, started by scripts/linux/run-tests.sh (scripts/check-linux.ps1
# sends the archives), and writes nothing outside <work folder>. It never opens a window.
# Usage: sh test-install.sh <asciitect-VERSION-linux-ARCH.tar.gz> <work folder>
# Needs: tar, readelf, awk, cmp, diff, gio, desktop-file-validate, update-mime-database,
# update-desktop-database, and ldd for the arm64 archive (the Pi loads that program).
set -u

fail() {
    echo "FAIL $1"
    exit 1
}

[ $# -eq 2 ] || fail "usage: test-install.sh <archive.tar.gz> <work folder>"
archive=$1
work=$2
[ -f "$archive" ] || fail "no archive at $archive"
[ -n "$work" ] || fail "the work folder is empty"

# The architecture comes from the archive name, which names the folder inside as well.
file=$(basename "$archive")
case $file in
    asciitect-*-linux-x86_64.tar.gz) arch=x86_64 machine='X86-64' ;;
    asciitect-*-linux-arm64.tar.gz) arch=arm64 machine='AArch64' ;;
    *) fail "unexpected archive name $file" ;;
esac
name=${file%.tar.gz}

for tool in tar readelf awk cmp diff gio desktop-file-validate update-mime-database update-desktop-database; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is not installed here: the check cannot run"
done
[ "$arch" = arm64 ] && { command -v ldd >/dev/null 2>&1 || fail "ldd is not installed here: the check cannot run"; }

# A sample drawing, beside this script, to ask the desktop what a .asciitect file is.
here=$(cd "$(dirname "$0")" && pwd)
sample="$here/../sample.asciitect"
[ -f "$sample" ] || fail "no sample drawing at $sample"

# A home whose name needs quoting in a desktop entry: space, quotes, dollar, backslash. Not %:
# install.sh doubles it as the rules ask, but GLib checks the program path without undoing it.
extract="$work/unpacked-$arch"
home="$work/home sp'ace \"q\" \$d \\b"
rm -rf "$extract" "$home"
mkdir -p "$extract" "$home" || fail "cannot create the work folders in $work"

# --- The archive: exactly these entries, with these modes. --------------------------------------
listing="$extract/listing.txt"
tar -tvzf "$archive" > "$listing" || fail "tar cannot read $file"
# A mode and a path per line, whichever tar wrote the listing (GNU or bsdtar: the mode is the
# first field, the path the last; a leading ./ and a trailing / are not part of the name).
awk '{ n = $NF; sub(/^\.\//, "", n); sub(/\/$/, "", n); print $1 " " n }' "$listing" | LC_ALL=C sort > "$extract/found.txt"
{
    echo "drwxr-xr-x $name"
    echo "drwxr-xr-x $name/icons"
    for exec_file in asciitect install.sh uninstall.sh; do echo "-rwxr-xr-x $name/$exec_file"; done
    for plain_file in README.txt LICENSE.txt THIRD-PARTY-NOTICES.txt; do echo "-rw-r--r-- $name/$plain_file"; done
    for size in 16 24 32 48 256; do echo "-rw-r--r-- $name/icons/asciitect-$size.png"; done
} | LC_ALL=C sort > "$extract/expected.txt"
if ! diff "$extract/expected.txt" "$extract/found.txt" > "$extract/difference.txt"; then
    echo "FAIL the entries or modes of $file are not the expected ones (< expected, > found):"
    cat "$extract/difference.txt"
    exit 1
fi

# --- The program, once unpacked. ----------------------------------------------------------------
tar -xzf "$archive" -C "$extract" || fail "tar cannot unpack $file"
package="$extract/$name"
exe="$package/asciitect"
[ -x "$exe" ] || fail "the unpacked program is not executable"

header=$(readelf -h "$exe") || fail "readelf cannot read the program"
echo "$header" | grep -q "Machine:.*$machine" || fail "the $arch program is not built for $machine"

needs=$(readelf -V "$exe") || fail "readelf cannot read the version needs of the program"
glibc=$(echo "$needs" | grep -o 'GLIBC_2\.[0-9][0-9]*' | sed 's/^GLIBC_2\.//' | sort -n | tail -n 1)
[ -n "$glibc" ] || fail "the program asks for no GLIBC version: readelf shows nothing to check"
[ "$glibc" -le 31 ] || fail "the program needs glibc 2.$glibc: the floor is 2.31"

sections=$(readelf -S "$exe") || fail "readelf cannot read the sections of the program"
echo "$sections" | grep -q '\.text' || fail "readelf shows no .text section: the check cannot see the program"
! echo "$sections" | grep -q '\.symtab' || fail "the program still carries its symbol table (.symtab)"

if [ "$arch" = arm64 ]; then
    libraries=$(ldd "$exe" 2>&1) || fail "ldd cannot read the program: $libraries"
    echo "$libraries" | grep -q 'libc\.so' || fail "ldd lists no libc: $libraries"
    ! echo "$libraries" | grep -q 'not found' || fail "a library is missing here: $(echo "$libraries" | grep 'not found' | tr '\n' ' ')"
fi

# --- Install, in a home that is not the user's. -------------------------------------------------
export HOME="$home"
unset XDG_DATA_HOME XDG_CONFIG_HOME
data="$home/.local/share"
installed="$home/.local/bin/asciitect"
entry="$data/applications/asciitect.desktop"
mimexml="$data/mime/packages/asciitect.xml"

# What the desktop takes the sample drawing for.
seen() {
    gio info -a standard::content-type "$sample" | sed -n 's/^ *standard::content-type: //p'
}
[ "$(seen)" != application/x-asciitect ] || fail "the file type exists before the install: the check would prove nothing"

# The program and arguments a desktop entry launches, one per line: its Exec= line undone by the
# Desktop Entry rules (string escapes, then quoted arguments, then %%).
launched() {
    sed -n 's/^Exec=//p' "$1" | awk '{
        s = ""
        for (i = 1; i <= length($0); i++) {
            c = substr($0, i, 1)
            if (c == "\\" && substr($0, i + 1, 1) == "\\") i++
            s = s c
        }
        arg = ""; quoted = 0
        for (i = 1; i <= length(s); i++) {
            c = substr(s, i, 1)
            if (quoted && c == "\\") { i++; arg = arg substr(s, i, 1) }
            else if (c == "\"") quoted = !quoted
            else if (!quoted && c == " ") { if (arg != "") print arg; arg = "" }
            else arg = arg c
        }
        if (arg != "") print arg
    }' | sed 's/%%/%/g'
}

# The user's own data, where the program keeps it: the removal must leave it alone.
mkdir -p "$data/asciitect/recovery" || fail "cannot create the user data folder"
echo "a drawing the user wants to keep" > "$data/asciitect/recovery/keep.asciitect"

install_output=$(sh "$package/install.sh" 2>&1) || fail "install.sh failed: $install_output"

[ -f "$installed" ] || fail "the program is not installed in ~/.local/bin"
[ "$(ls -ld "$installed" | cut -c1-10)" = "-rwxr-xr-x" ] || fail "the installed program is not mode 0755"
cmp -s "$installed" "$exe" || fail "the installed program differs from the one in the archive"
for size in 16 24 32 48 256; do
    icon="$data/icons/hicolor/${size}x${size}/apps/asciitect.png"
    [ -f "$icon" ] || fail "the ${size}x${size} icon is not installed"
    cmp -s "$icon" "$package/icons/asciitect-$size.png" || fail "the ${size}x${size} icon differs from the archive's"
done

[ -f "$entry" ] || fail "the menu entry asciitect.desktop is not installed"
checked=$(desktop-file-validate "$entry" 2>&1) || fail "desktop-file-validate rejects the menu entry: $checked"
[ -z "$checked" ] || fail "desktop-file-validate has remarks on the menu entry: $checked"
expected_launch="$installed
%f"
[ "$(launched "$entry")" = "$expected_launch" ] || fail "the menu entry launches $(launched "$entry" | tr '\n' ' ') instead of $installed %f"
grep -qx 'Icon=asciitect' "$entry" || fail "the menu entry has not Icon=asciitect"
grep -qx 'MimeType=application/x-asciitect;' "$entry" || fail "the menu entry has not MimeType=application/x-asciitect;"
grep -qx 'StartupWMClass=asciitect' "$entry" || fail "the menu entry has not StartupWMClass=asciitect"

[ -f "$mimexml" ] || fail "the file type is not declared (asciitect.xml)"
grep -q 'sub-class-of type="text/plain"' "$mimexml" || fail "the file type is not a kind of text/plain"
[ "$(seen)" = application/x-asciitect ] || fail "a .asciitect file is taken for '$(seen)' and not for application/x-asciitect"
default_app=$(gio mime application/x-asciitect 2>&1)
echo "$default_app" | head -n 1 | grep -q 'asciitect\.desktop' || fail "a .asciitect file does not open in Asciitect: $default_app"

# --- Uninstall. ---------------------------------------------------------------------------------
uninstall_output=$(sh "$package/uninstall.sh" 2>&1) || fail "uninstall.sh failed: $uninstall_output"
for left in "$installed" "$entry" "$mimexml"; do
    [ ! -e "$left" ] || fail "uninstall.sh left $left"
done
for size in 16 24 32 48 256; do
    [ ! -e "$data/icons/hicolor/${size}x${size}/apps/asciitect.png" ] || fail "uninstall.sh left the ${size}x${size} icon"
done
[ "$(seen)" != application/x-asciitect ] || fail "the desktop still knows the file type after the removal"
[ "$(cat "$data/asciitect/recovery/keep.asciitect" 2>/dev/null)" = "a drawing the user wants to keep" ] || fail "uninstall.sh touched the user's data"
echo "$uninstall_output" | grep -q 'are kept' || fail "uninstall.sh does not say that the user's data is kept: $uninstall_output"

rm -rf "$extract" "$home"
echo "$arch: $machine program, highest glibc 2.$glibc (floor 2.31), no symbol table, installed under an odd home, took the file type, then removed"
echo "PACKAGE $arch PASS"
