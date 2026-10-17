#!/bin/sh
# Runs on the Raspberry Pi, inside the run folder it lives in. check-linux.ps1 sends the folder
# and starts this script under flock, so passes of different working copies never overlap.
# Layout of the run folder:
#   bin/tests/   the test binaries           bin/exe/    the programs the tests start
#   src/         crates/ and packaging/      packages/   release archives to try (may be empty)
#   tests.tsv    <test binary> TAB <crate folder, relative to the run folder>
#   links.tsv    <Windows path> TAB <target, relative to the run folder> TAB <folder, relative>
# Nothing here may reach outside the run folder: the Pi also runs a bot that must not be disturbed.
set -u

RUN=$(cd "$(dirname "$0")" && pwd) || exit 1
cd "$RUN" || exit 1

# No window may open on the Pi's screen, and nothing may land in the real profile.
export HOME="$RUN/home" TMPDIR="$RUN/tmp"
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME XDG_STATE_HOME XDG_RUNTIME_DIR \
    WAYLAND_DISPLAY DISPLAY DBUS_SESSION_BUS_ADDRESS
mkdir -p "$HOME" "$TMPDIR" "$RUN/logs" "$RUN/install"
chmod +x bin/tests/* bin/exe/*

tab=$(printf '\t')
status=0
passed=0

# The tests were compiled on Windows: env!("CARGO_MANIFEST_DIR") and env!("CARGO_BIN_EXE_...")
# hold Windows paths. On Linux such a string has no slash, so it is one file name, looked up
# in the current folder. Each crate folder therefore gets a link of that exact name to the
# crate (or to the program); a ".." behind a link climbs from the link's target.
# read -r: the backslashes of the Windows names must stay as they are.
while IFS=$tab read -r name target dir; do
    [ -n "$name" ] || continue
    ln -s "$RUN/$target" "$RUN/$dir/$name" || status=1
done < "$RUN/links.tsv"

# Each test binary runs in its crate folder, as cargo test does. Its input is /dev/null:
# tests.tsv is this loop's input and a test must not eat it. A program name without a slash
# (Command::new of a CARGO_BIN_EXE_ link) is searched in PATH, not in the current folder, so
# the crate folder, by its full name, comes last in the PATH of that test.
while IFS=$tab read -r bin dir; do
    [ -n "$bin" ] || continue
    log="$RUN/logs/$bin.log"
    if ! (cd "$RUN/$dir" && PATH="$PATH:$RUN/$dir" && timeout 1200 nice -n 19 "$RUN/bin/tests/$bin" -q --test-threads=2) < /dev/null > "$log" 2>&1; then
        echo "FAILED: $bin"
        tail -n 40 "$log"
        status=1
    fi
    for n in $(sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' "$log"); do
        passed=$((passed + n))
    done
done < "$RUN/tests.tsv"

# The release archives given to check-linux.ps1 -Packages, tried in the install folder.
for archive in "$RUN"/packages/*.tar.gz; do
    [ -e "$archive" ] || continue
    if ! nice -n 19 sh "$RUN/src/packaging/linux/test-install.sh" "$archive" "$RUN/install" < /dev/null; then
        echo "FAILED: install test of $(basename "$archive")"
        status=1
    fi
done

echo "LINUX passed=$passed status=$status"
exit $status
