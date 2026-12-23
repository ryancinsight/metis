#!/usr/bin/env bash
# Run inside the workflow's private D-Bus session.
set -euo pipefail
[[ "${RUNNER_ENVIRONMENT:-}" == github-hosted ]] || exit 2
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'
exec /usr/bin/python3 scripts/native_input/linux_atspi.py "$1"
