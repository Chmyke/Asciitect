#!/bin/sh
# Runs on the Raspberry Pi, inside the run folder it lives in. check-linux.ps1 sends the folder
# and starts this script under flock, so passes of different working copies never overlap.
# Layout of the run folder:
#   bin/tests/   the test binaries           bin/exe/    the programs the tests start
#   src/         crates/ and packaging/      packages/   release archives to try (may be empty)
#   tests.tsv    <test binary> TAB <crate folder, relative to the run folder>
#   links.tsv    <Windows path> TAB <target, relative to the run folder> TAB <folder, relative>
# Nothing here may reach outside the run folder: the Pi also runs a bot that must not be disturbed.
# At the end everything but logs/ is removed, so each working copy leaves a few kilobytes.
set -u

RUN=$(cd "$(dirname "$0")" && pwd) || exit 1
cd "$RUN" || exit 1

# No window may open on the Pi's screen, and nothing may land in the real profile.
# ASCIITECT_REQUIRE_WINDOW is for the PC only: here the tests that need a window must skip.
export HOME="$RUN/home" TMPDIR="$RUN/tmp"
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME XDG_STATE_HOME XDG_RUNTIME_DIR \
    WAYLAND_DISPLAY DISPLAY DBUS_SESSION_BUS_ADDRESS ASCIITECT_REQUIRE_WINDOW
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
    if ! ln -s "$RUN/$target" "$RUN/$dir/$name"; then
        echo "FAILED: link $name"
        status=1
    fi
done < "$RUN/links.tsv"

# Each test binary runs in its crate folder, as cargo test does. Its input is /dev/null:
# tests.tsv is this loop's input and a test must not eat it. A program name without a slash
# (Command::new of a CARGO_BIN_EXE_ link) is searched in PATH, not in the current folder, so
# the crate folder, by its full name, comes last in the PATH of that test.
# timeout ends a test binary it started after 20 minutes (and kills it 30 seconds later if the
# first signal was not enough); nothing else is ever stopped.
ran=0
while IFS=$tab read -r bin dir; do
    [ -n "$bin" ] || continue
    ran=$((ran + 1))
    log="$RUN/logs/$bin.log"
    if ! (cd "$RUN/$dir" && PATH="$PATH:$RUN/$dir" && timeout -k 30 1200 nice -n 19 "$RUN/bin/tests/$bin" -q --test-threads=2) < /dev/null > "$log" 2>&1; then
        echo "FAILED: $bin"
        tail -n 40 "$log"
        status=1
    fi
    for n in $(sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' "$log"); do
        passed=$((passed + n))
    done
done < "$RUN/tests.tsv"

# What ran must be what was sent: a pass that ran nothing, or fewer binaries than tests.tsv
# lists (a line the loop could not read), is a failure and not a quiet success.
sent=$(grep -c . "$RUN/tests.tsv" 2>/dev/null)
sent=${sent:-0}
if [ "$ran" -eq 0 ] || [ "$ran" -ne "$sent" ]; then
    echo "FAILED: ran $ran of $sent test binaries"
    status=1
fi

# The release archives given to check-linux.ps1 -Packages, tried in the install folder.
for archive in "$RUN"/packages/*.tar.gz; do
    [ -e "$archive" ] || continue
    if ! nice -n 19 sh "$RUN/src/packaging/linux/test-install.sh" "$archive" "$RUN/install" < /dev/null; then
        echo "FAILED: install test of $(basename "$archive")"
        status=1
    fi
done

# Everything but the logs goes, whatever the verdict: the Pi keeps a few kilobytes per working
# copy. Only a folder that is plainly a run folder is emptied.
if [ -f "$RUN/tests.tsv" ] && [ -f "$RUN/links.tsv" ] && [ -f "$RUN/run.sh" ]; then
    for entry in "$RUN"/* "$RUN"/.[!.]*; do
        [ "$entry" = "$RUN/logs" ] && continue
        { [ -e "$entry" ] || [ -L "$entry" ]; } || continue
        if ! rm -rf "$entry"; then
            echo "FAILED: could not remove $entry"
            status=1
        fi
    done
fi

# A test that skips says so on its own line; they are listed so that a pass on the Pi does not
# claim more than it ran. (libtest prints dots without a newline: the line may start with them.)
grep -h 'SKIPPED:' "$RUN"/logs/* 2>/dev/null | sed 's/^.*SKIPPED:/SKIPPED:/' || true

echo "LINUX passed=$passed status=$status"
exit $status
