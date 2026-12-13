#!/usr/bin/env bash
# Use only under xvfb-run and dbus-run-session. All input targets the test display.
set -euo pipefail
export XMODIFIERS=@im=ibus
ibus-daemon --daemonize --xim --panel disable --config disable
deadline=$((SECONDS+15))
until ibus engine anthy && [[ "$(ibus engine)" == anthy ]]; do
    if (( SECONDS >= deadline )); then echo 'Anthy is unavailable' >&2; exit 1; fi
    sleep 0.1
done
log=$(mktemp)
"$1" 3042 --cancel >"$log" &
app=$!
trap 'cat "$log"; rm -f "$log"; kill "$app" 2>/dev/null || true' EXIT
window=$(xdotool search --sync --onlyvisible --all --pid "$app" --name '^Metis IME verification$' | head -1)
xdotool windowfocus --sync "$window"
await_phase() {
    local deadline=$((SECONDS+8))
    until [[ "$(sed -n "${1}p" "$log")" == "$2" ]]; do
        if ! kill -0 "$app" || (( SECONDS >= deadline )); then
            echo "Missing IME event $2 on $(ibus engine)" >&2
            exit 1
        fi
        sleep 0.05
    done
}
await_phase 1 ready
ibus engine anthy
xdotool key a
await_phase 2 preview
xdotool key Return
await_phase 3 commit
xdotool key a
await_phase 4 preview
xdotool key Escape
await_phase 5 cancel
wait "$app"
