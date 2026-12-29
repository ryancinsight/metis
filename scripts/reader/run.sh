#!/bin/sh
# Intended for a disposable Debian guest with its own user. Never attach to
# the caller's X display, D-Bus, accessibility bus, audio server or profile.
set -eu
case "${1:-}" in
    chromium|firefox-esr) ;;
    *) echo 'Usage: sh scripts/reader/run.sh chromium|firefox-esr' >&2; exit 2 ;;
esac
umask 077
root=$(CDPATH='' cd -- "$(dirname "$0")/../.." && pwd)
test -f "$root/output/browser/metis_web_bg.wasm"
private=$(mktemp -d)
trap 'rm -rf -- "$private"' EXIT
timeout -k 5 100 env -i PATH=/usr/bin:/bin LANG=C.UTF-8 HOME="$private" \
    XDG_CONFIG_HOME="$private/config" XDG_CACHE_HOME="$private/cache" \
    XDG_RUNTIME_DIR="$private" TMPDIR="$private" GSETTINGS_BACKEND=memory \
    GNOME_ACCESSIBILITY=1 GTK_MODULES=gail:atk-bridge \
    xvfb-run -a -s '-screen 0 1440x1000x24' dbus-run-session -- \
    sh -c 'exec python3 -Bu "$1" "$2" >"$HOME/report"' reader \
    "$root/scripts/reader/capture.py" "$1" >"$private/session.log" 2>&1 || {
    tail -n 8 "$private/session.log" >&2
    exit 1
}
cat "$private/report"
