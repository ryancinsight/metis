# Same session setup, IME and physical keyboard sequence for both revisions.
param([Parameter(Mandatory)][ValidateSet('original','candidate')][string]$Source)
$ErrorActionPreference = 'Stop'
$tree = if ($Source -eq 'original') { 'original' } else { '.' }
$revision = git -C $tree rev-parse HEAD
$directory = "output/ime/$Source"
& "$PSScriptRoot/session.ps1" -Exercise {
    python -B -S scripts/python_native_ime_capture.py --layout japanese `
        --command "$tree/target/debug/metis-app.exe" --argument=--metis-native-window `
        --argument=60 --argument=2 --argument=0.2 --source-revision $revision `
        --manifest "$directory/trace.json" --output-dir $directory
    $code = $LASTEXITCODE
    $trace = Get-Content -Raw -Encoding UTF8 "$directory/trace.json" | ConvertFrom-Json
    if ($trace.source_revision -cne $revision) { throw 'Wrong application revision' }
    if ($Source -eq 'original') {
        if ($code -ne 2 -or $trace.ime_journey.status -ne 'blocked' -or
            $trace.ime_journey.reason -notmatch 'preedit_value_unchanged.+False.+preview_bytes=15, literal_keys=True') {
            throw 'Did not reproduce the original eleven committed Latin keys'
        }
        Write-Host 'Confirmed original preview violation'
    } elseif ($code -ne 0 -or $trace.status -ne 'passed' -or $trace.ime_journey.status -ne 'passed') {
        throw 'Candidate did not complete the native Japanese journey'
    }
}
# The original exits 2 only for the specific reproduced failure above.
exit 0
