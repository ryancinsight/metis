# Each step runs in a fresh interpreter. Restore the desktop's language
# list and input override before another control can claim the keyboard.
param([Parameter(Mandatory)][ValidateSet('reference','package')][string]$Control)
$ErrorActionPreference = 'Stop'
& './scripts/native_input/windows/session.ps1' -Exercise {
    if ($Control -eq 'reference') {
        $env:PYTHONPATH = (Resolve-Path scripts).Path
        powershell.exe -NoProfile -STA -File ./scripts/native_input/windows/reference.ps1 -RequireJapanese
        $result = $LASTEXITCODE
        Write-Host "Independent Japanese edit exit $result"
    } else {
        Push-Location output/ime/package
        try {
            python -I -B -S verify.py --capture
            $result = $LASTEXITCODE
            Write-Host "Packaged capture exit $result"
        } finally {
            Pop-Location
        }
    }
    if ($result -ne 0) { throw "Japanese input unverified in $Control (exit $result)" }
}
