# Both UIA clients start with 60, 2, 0.2. Editing to 75, 2.5, 0.5 gives
# 37.5 mcg/min or 2.25 mg/hr, which divided by 2.5 mg/mL is 0.9 mL/hr.
param([Parameter(Mandatory)][ValidateSet('native', 'webview2')][string] $Surface)

$ErrorActionPreference = 'Stop'
$mode = if ($Surface -eq 'native') { '--metis-native-window' } else { '--metis-webview' }
$folder = New-Item -ItemType Directory -Force "output/$Surface-numbers"
python -S scripts/python_native_accessibility.py --surface $Surface --edit-numbers --screen --client-size 800 600 `
    --command target/debug/metis-app.exe "--argument=$mode" `
    --argument=60 --argument=2 --argument=0.2 --patient-value A11Y-V03 `
    --initial-output "$folder/initial.png" --output "$folder/after.png" `
    --manifest "$folder/trace.json"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$trace = Get-Content -Raw "$folder/trace.json" | ConvertFrom-Json
if (-not $trace.pixels_changed -or $trace.uia.numbers.Count -ne 3 -or
    $trace.uia.value.before -cne 'demo' -or $trace.uia.value.after -cne 'A11Y-V03') {
    throw "Missing field edits for $Surface"
}
if ($Surface -eq 'native') {
    if ($trace.uia.status -cne 'Rate: 0.900 mL/hr (2.25 mg/hr)') {
        throw "Unexpected native result: $($trace.uia.status)"
    }
} elseif ($trace.uia.status -cne 'Rate 0.9 mL/hour; drug 2.25 mg/hour; audit 2') {
    throw "Unexpected WebView2 result: $($trace.uia.status)"
}
