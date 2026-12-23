#!/usr/bin/env bash
# Isolate all reader settings, speech logs and keyboard events.
set -euo pipefail
[[ "${RUNNER_ENVIRONMENT:-}" == github-hosted ]] || exit 2
runtime=$(mktemp -d)
export XDG_RUNTIME_DIR=$runtime
export XDG_CONFIG_HOME=$runtime/config
export XDG_CACHE_HOME=$runtime/cache
export GSETTINGS_BACKEND=memory
log=$runtime/orca.log
if [[ -n ${METIS_NESTED_WINDOW:-} ]]; then
    # Orca 46 can use X11 for its keyboard service. Keep the form Wayland-only.
    export GDK_BACKEND=x11
    wm=
else
    openbox >"$runtime/openbox.log" 2>&1 &
    wm=$!
fi
pulseaudio --start --exit-idle-time=-1
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'
# Orca 46 opens a regular debug file with block buffering. Writing to
# its private terminal gives line buffering, and script flushes each record.
script --quiet --flush --return --command 'orca --debug --debug-file=/dev/tty' "$log" \
    </dev/null >"$runtime/console.log" 2>&1 &
reader=$!
trap 'kill "$reader" ${wm:+"$wm"} 2>/dev/null || true; pulseaudio --kill || true; rm -rf "$runtime"' EXIT
deadline=$((SECONDS+25))
until [[ -f "$log" ]] && grep -qiE 'Orca.*(initialized|startup complete|ready)|SPEECH OUTPUT:' "$log"; do
    if ! kill -0 "$reader" || (( SECONDS >= deadline )); then
        echo 'Orca initialization failed' >&2
        tail -8 "$runtime/console.log" >&2
        exit 1
    fi
    sleep 0.1
done
/usr/bin/python3 scripts/native_input/reader.py "$1" "$log"
