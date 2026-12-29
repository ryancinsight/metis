param([Parameter(Mandatory)][string]$Method, [Parameter(Mandatory)][string]$Layout)
$ErrorActionPreference = 'Stop'
& './scripts/native_input/windows/session.ps1' -Exercise {
    python -B -S scripts/native_input/windows/activation.py $Method $Layout
    if ($LASTEXITCODE) { throw "No exact commit for $Method $Layout" }
}
