#!/usr/bin/env bash
# Run under xvfb-run -a -s '-screen 0 2048x1600x24'. Only the private
# compositor uses X11. Its children cannot connect through XWayland.
set -euo pipefail
if [[ $# != 1 || ! -x $1 || $OSTYPE != linux* || ${RUNNER_ENVIRONMENT:-} != github-hosted ||
      ! ${DISPLAY:-} =~ ^:[0-9]+$ || ${XAUTHORITY:-} != */xvfb-run.*/Xauthority ]]; then
    echo "Requires an installed executable and a private xvfb-run on a hosted runner" >&2
    exit 2
fi
unset WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK WINIT_UNIX_BACKEND
runtime=$(mktemp -d)
export XDG_RUNTIME_DIR=$runtime XDG_CONFIG_HOME=$runtime/config XDG_CACHE_HOME=$runtime/cache
export GSETTINGS_BACKEND=memory
cleanup() {
    local status=$? pid
    for pid in "${compositor:-}" "${manager:-}"; do
        [[ -n $pid ]] || continue
        kill "$pid" 2>/dev/null || true
        wait "$pid" || true
    done
    if (( status != 0 )); then
        tail -20 "$runtime"/*.log >&2 || true
    fi
    rm -rf "$runtime"
}
trap cleanup EXIT
mkdir "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$runtime/work"
cat >"$runtime/sway.conf" <<'CONF'
xwayland disable
default_border none
output * scale 2
CONF

# wlroots' X11 backend reads EWMH atoms at startup. Give the private
# display a window manager before Sway identifies its top-level window.
openbox >"$runtime/openbox.log" 2>&1 &
manager=$!
deadline=$((SECONDS + 10))
until xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'; do
    kill -0 "$manager" && (( SECONDS < deadline )) || exit 1
    sleep .1
done
WLR_BACKENDS=x11 WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$runtime/sway.conf" >"$runtime/sway.log" 2>&1 &
compositor=$!
deadline=$((SECONDS + 10))
until WAYLAND_DISPLAY=$(find "$runtime" -maxdepth 1 -type s -name 'wayland-*' -print -quit) &&
      SWAYSOCK=$(find "$runtime" -maxdepth 1 -type s -name 'sway-ipc*' -print -quit) &&
      [[ -S $WAYLAND_DISPLAY && -S $SWAYSOCK ]] &&
      handle=$(xdotool getactivewindow 2>/dev/null) && [[ $handle -gt 0 ]]; do
    kill -0 "$compositor" && (( SECONDS < deadline )) || exit 1
    sleep .1
done
export WAYLAND_DISPLAY SWAYSOCK
xdotool windowfocus "$handle"
python3 -B -S "$(dirname "$0")/wayland.py" "$1" "$handle" "$compositor"
