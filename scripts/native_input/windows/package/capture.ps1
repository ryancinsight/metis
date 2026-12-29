# Each step runs in a fresh interpreter. Restore the desktop's language
# list and input override before another control can claim the keyboard.
param([Parameter(Mandatory)][ValidateSet('reference','package')][string]$Control,
      [switch]$DedicatedDesktop)
$ErrorActionPreference = 'Stop'
# Activate the session-wide profile on Default. Only the test windows
# belong on the dedicated desktop. Restore it before profile teardown.
& './scripts/native_input/windows/session.ps1' -Exercise {
    if ($DedicatedDesktop) {
        python -I -B -S scripts/native_input/windows/desktop.py $Control
        if ($LASTEXITCODE) { throw "Dedicated desktop test failed in $Control ($LASTEXITCODE)" }
    } else {
        & ./scripts/native_input/windows/package/exercise.ps1 -Control $Control
    }
}
