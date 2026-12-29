# The reference and packaged form are independent. A diagnostic capture
# after a failed reference cannot turn the combined result green.
$ErrorActionPreference = 'Stop'
$env:PYTHONPATH = (Resolve-Path scripts).Path
& './scripts/native_input/windows/session.ps1' -Exercise {
    powershell.exe -NoProfile -STA -File ./scripts/native_input/windows/reference.ps1 -RequireJapanese
    $referenceExit = $LASTEXITCODE
    Write-Host "Independent Japanese edit exit $referenceExit"
    # Start on the U.S. keyboard. The unmodified kit then requests
    # Japanese on the form's own thread once it has keyboard focus.
    Set-WinDefaultInputMethodOverride -InputTip '0409:00000409'
    Add-Type -AssemblyName System.Windows.Forms
    $us = [System.Windows.Forms.InputLanguage]::InstalledInputLanguages |
        Where-Object { $_.Handle.ToInt64() -eq 0x04090409 } | Select-Object -First 1
    if (!$us) { throw 'Missing U.S. keyboard' }
    [System.Windows.Forms.InputLanguage]::CurrentInputLanguage = $us
    Remove-Item Env:PYTHONPATH
    Push-Location output/ime/package
    try {
        python -I -B -S verify.py --capture
        $captureExit = $LASTEXITCODE
        Write-Host "Packaged capture exit $captureExit"
        if ($captureExit -ne 0 -or $referenceExit -ne 0) {
            throw "Japanese input unverified (reference=$referenceExit, capture=$captureExit)"
        }
    } finally {
        Pop-Location
    }
}
