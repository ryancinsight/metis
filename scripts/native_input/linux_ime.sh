#!/usr/bin/env bash
# Use only under xvfb-run and dbus-run-session. All input targets the test display.
set -euo pipefail
[[ "${RUNNER_ENVIRONMENT:-}" == github-hosted ]] || exit 2
export XMODIFIERS=@im=ibus
# The KKC engine consults the IBus config service when it starts.
ibus-daemon --daemonize --xim --panel disable
deadline=$((SECONDS+12))
until ibus list-engine 2>/dev/null | grep 'kkc ' && xprop -root XIM_SERVERS | grep '@server=ibus'; do
    if (( SECONDS >= deadline )); then echo 'IBus XIM is unavailable' >&2; exit 1; fi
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
ibus engine kkc
[[ "$(ibus engine)" == kkc ]]
xdotool key a
await_phase 2 preview
xdotool key Return
await_phase 3 commit
xdotool key a
await_phase 4 preview
xdotool key Escape
await_phase 5 cancel
wait "$app"
