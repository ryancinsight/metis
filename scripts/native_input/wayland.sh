#!/usr/bin/env bash
# A private X server drives the nested compositor keyboard. The application
# and IME inherit only the Wayland socket, so XIM cannot satisfy the probe.
set -euo pipefail
[[ ${RUNNER_ENVIRONMENT:-} == github-hosted && -n ${DISPLAY:-} ]] || exit 2
runtime=$(mktemp -d)
export XDG_RUNTIME_DIR=$runtime XDG_CONFIG_HOME=$runtime/config XDG_CACHE_HOME=$runtime/cache
export GSETTINGS_BACKEND=memory
mkdir -p "$XDG_CONFIG_HOME/fcitx5"
printf 'xwayland disable\ndefault_border none\n' >"$runtime/sway.conf"
# wlroots needs EWMH atoms before creating the X11 output. A bare
# Xvfb has no _NET_WM_NAME or _NET_WM_PID and produces an untitled window.
openbox >"$runtime/openbox.log" 2>&1 &
manager=$!
deadline=$((SECONDS+10))
until xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id'; do
    kill -0 "$manager" && (( SECONDS < deadline )) || { cat "$runtime/openbox.log"; exit 1; }
    sleep .1
done
WLR_BACKENDS=x11 WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$runtime/sway.conf" >"$runtime/sway.log" 2>&1 &
compositor=$!
cleanup() {
    # Fcitx writes its profile during shutdown. Reap the owning clients
    # before stopping their display and removing the configuration tree.
    local pid
    for pid in "${app:-}" "${engine:-}" "$compositor" "$manager"; do
        [[ -n "$pid" ]] || continue
        kill "$pid" 2>/dev/null || true
        wait "$pid" || true
    done
    rm -rf "$runtime"
}
trap cleanup EXIT
trap 'echo "Nested Wayland failed at $LINENO"; tail -12 "$runtime/sway.log"; if [[ -e $runtime/engine.log ]]; then tail -15 "$runtime/engine.log"; fi' ERR
deadline=$((SECONDS+10))
# The socket lock alone does not imply IPC readiness or a mapped output.
# Sway is the only X11 client on this display with a toplevel window.
until WAYLAND_DISPLAY=$(find "$runtime" -name 'wayland-*' -type s -print -quit) &&
      SWAYSOCK=$(find "$runtime" -name 'sway-ipc*' -type s -print -quit) &&
      [[ -S "$WAYLAND_DISPLAY" && -S "$SWAYSOCK" ]] &&
      handle=$(xdotool getactivewindow 2>/dev/null) && [[ "$handle" -gt 0 ]]; do
    kill -0 "$compositor" && (( SECONDS < deadline )) || { cat "$runtime/sway.log"; exit 1; }
    sleep .1
done
export WAYLAND_DISPLAY SWAYSOCK
xdotool getwindowname "$handle"
xdotool windowfocus --sync "$handle"
export METIS_NESTED_WINDOW="$handle"
if [[ "$1" == reader ]]; then
    bash scripts/native_input/linux_reader.sh "$2"
    exit
fi
[[ "$1" == ime ]] || exit 2
cat >"$XDG_CONFIG_HOME/fcitx5/profile" <<'PROFILE'
[Groups/0]
Name=Default
Default Layout=us
DefaultIM=pinyin

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[Groups/0/Items/1]
Name=pinyin
Layout=

[GroupOrder]
0=Default
PROFILE
env -u DISPLAY fcitx5 --disable=classicui,notifications -D >"$runtime/engine.log" 2>&1 &
engine=$!
gdbus wait --session --timeout 10 org.fcitx.Fcitx5
kill -0 "$engine"
env -u DISPLAY "$2" 4F60 --cancel >"$runtime/phases" &
app=$!
phase() {
    local end=$((SECONDS+8))
    until [[ $(sed -n "${1}p" "$runtime/phases") == "$2" ]]; do
        kill -0 "$app" && (( SECONDS < end )) || { cat "$runtime/phases"; return 1; }
        sleep .05
    done
    echo "Wayland $2"
}
key() {
    [[ $(xdotool getwindowfocus -f) == "$handle" ]]
    xdotool key "$@"
}
phase 1 ready
swaymsg -t get_tree | python3 -c 'import json,sys
def walk(n):
    yield n
    for c in n["nodes"]+n["floating_nodes"]: yield from walk(c)
assert any(n.get("pid")==int(sys.argv[1]) and n["focused"] and n["shell"]=="xdg_shell" for n in walk(json.load(sys.stdin)))' "$app"
# The controller bus name can precede both input method discovery and
# the seat's text-input focus. Request the desired state on that context
# until it is observable. Never repeat the physical input below.
deadline=$((SECONDS+5))
until env -u DISPLAY fcitx5-remote -o &&
      env -u DISPLAY fcitx5-remote -s pinyin &&
      env -u DISPLAY fcitx5-remote -n | grep -x pinyin; do
    kill -0 "$engine" && (( SECONDS < deadline )) || { tail -20 "$runtime/engine.log"; exit 1; }
    sleep .1
done
key n i
phase 2 preview
key space
phase 3 commit
key n i
phase 4 preview
key Escape
phase 5 cancel
wait "$app"
app=
