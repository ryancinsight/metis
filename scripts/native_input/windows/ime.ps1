# Only use installed input methods on this disposable desktop.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Requires a disposable desktop' }
$folder = New-Item -ItemType Directory -Force output/native-input/ime
$launch = @('--command', 'target/debug/metis-app.exe', '--argument=--metis-native-window',
            '--argument=60', '--argument=2', '--argument=0.2')
$env:PYTHONPATH = (Resolve-Path scripts).Path
$inventory = python -S -c 'import json, python_native_ime_host as host; print(json.dumps(host.installed_input_methods()))'
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host $inventory
$languages = $inventory | ConvertFrom-Json
$mode = @('--unicode-only')
if ($languages.language_tag -contains 'ja-JP') {
    $mode = @('--layout', 'japanese')
} elseif ($languages.language_tag -contains 'zh-CN' -or $languages.language_tag -contains 'zh-Hans-CN') {
    $mode = @('--layout', 'chinese-simplified')
} else {
    Write-Host '::warning::Installed Japanese or Chinese IME unavailable. Only direct Unicode input will run.'
}
python -S scripts/python_native_ime_capture.py @launch @mode `
  --output-dir "$folder" --manifest "$folder/trace.json" --source-revision $env:GITHUB_SHA
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
