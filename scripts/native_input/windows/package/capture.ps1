# The reference and packaged form are independent. A diagnostic capture
# after a failed reference cannot turn the combined result green.
$ErrorActionPreference = 'Stop'
$env:PYTHONPATH = (Resolve-Path scripts).Path
& './scripts/native_input/windows/session.ps1' -Exercise {
    # Observe the original input on the same desktop, before testing the
    # corrected sequence. This observation cannot qualify the new fixture.
    $env:METIS_REFERENCE_ORIGINAL = '1'
    try {
        powershell.exe -NoProfile -STA -File ./scripts/native_input/windows/reference.ps1
        if ($LASTEXITCODE) { throw 'Original reference input could not be observed' }
    } finally {
        Remove-Item Env:METIS_REFERENCE_ORIGINAL
    }
    powershell.exe -NoProfile -STA -File ./scripts/native_input/windows/reference.ps1 -RequireJapanese
    $referenceExit = $LASTEXITCODE
    Write-Host "Independent Japanese edit exit $referenceExit"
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
