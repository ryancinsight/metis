# Probe the native-only executable on a disposable Windows runner.
$ErrorActionPreference = 'Stop'
$folder = New-Item -ItemType Directory -Force output/native-input
$launch = @('--command', 'target/debug/metis-app.exe', '--argument=--metis-native-window',
            '--argument=60', '--argument=2', '--argument=0.2')
python -S scripts/python_native_accessibility.py @launch --surface native --patient-value A11Y-V03 `
  --initial-output "$folder/before.png" --output "$folder/after.png" --manifest "$folder/uia.json"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$trace = (Get-Content -Raw "$folder/uia.json" | ConvertFrom-Json).uia
$trace | Select-Object value,status | ConvertTo-Json
if ($trace.value.after -cne 'A11Y-V03' -or $trace.status -notmatch '0\.360? mL/hr' -or
    $trace.status -notmatch '0\.72 mg/hr') {
    throw 'UI Automation did not deliver the requested edit and calculation'
}
Get-WinUserLanguageList | Select-Object LanguageTag,InputMethodTips | ConvertTo-Json
Get-WindowsCapability -Online -Name 'Language.Basic~~~ja-JP*' | Select-Object Name,State
python -S scripts/python_native_ime_capture.py @launch --layout japanese `
  --output-dir "$folder/ime" --manifest "$folder/ime.json" --source-revision $env:GITHUB_SHA
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
