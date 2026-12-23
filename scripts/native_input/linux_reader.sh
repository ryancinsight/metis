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
# script owns the terminal, not the reader. Record the pid before exec
# so a second private display cannot inherit a reader from this one.
export METIS_READER_PID_FILE="$runtime/reader.pid"
script --quiet --flush --return --command 'echo $$ >"$METIS_READER_PID_FILE"; exec orca --replace --debug --debug-file=/dev/tty' "$log" \
    </dev/null >"$runtime/console.log" 2>&1 &
reader=$!
cleanup_reader() {
    if [[ -s $METIS_READER_PID_FILE ]] && kill -0 "$reader" 2>/dev/null; then
        local pid
        read -r pid <"$METIS_READER_PID_FILE"
        if [[ $pid =~ ^[0-9]+$ ]]; then
            kill -TERM "$pid" 2>/dev/null || true
            for _ in {1..30}; do
                kill -0 "$pid" 2>/dev/null || break
                sleep .1
            done
        fi
    fi
    kill "$reader" ${wm:+"$wm"} 2>/dev/null || true
    wait "$reader" || true
    pulseaudio --kill || true
    rm -rf "$runtime"
}
trap cleanup_reader EXIT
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
