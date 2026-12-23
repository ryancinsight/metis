# Enable the built-in Microsoft Japanese profile only for a disposable runner.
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
if ($languages.language_tag -contains 'ja-JP' -or $languages.language_tag -contains 'ja') {
    $mode = @('--layout', 'japanese')
} elseif ($languages.language_tag -contains 'zh-CN' -or $languages.language_tag -contains 'zh-Hans-CN') {
    $mode = @('--layout', 'chinese-simplified')
} else {
    Write-Host 'No active CJK profile. Verify direct input before registering the hosted Japanese profile.'
}
python -S scripts/python_native_ime_capture.py @launch @mode `
  --output-dir "$folder" --manifest "$folder/trace.json" --source-revision $env:GITHUB_SHA
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if ($mode[0] -eq '--unicode-only') {
    $dll = Join-Path $env:WINDIR 'System32/InputMethod/CHS/ChsIME.exe'
    $ja = Join-Path $env:WINDIR 'System32/InputMethod/JPN'
    Write-Host "Japanese input component present: $(Test-Path $ja)"
    Write-Host "Chinese input component present: $(Test-Path $dll)"
    if ($env:METIS_TYPING_PROCESS) {
        $log = Join-Path $env:RUNNER_TEMP 'metis-typing.log'
        $details = Join-Path $env:RUNNER_TEMP 'metis-ja-source/servicing.log'
        $installer = Get-Process -Id ([int]$env:METIS_TYPING_PROCESS) -ErrorAction SilentlyContinue
        if ($installer -and $installer.ProcessName -eq 'Dism') {
            if (!$installer.WaitForExit(90000)) {
                Get-Content -Tail 8 $log
                if (Test-Path $details) { Get-Content -Tail 5 $details }
                throw 'Component installation did not finish during the desktop build'
            }
        }
        Get-Content -Tail 8 $log
        Get-Content -Tail 8 "$log.err"
    }
    $name = 'Language.Basic~~~ja-JP~0.0.1.0'
    $installed = Get-WindowsCapability -Online -Name $name
    $installed | Format-Table Name,State
    if ($installed.State -ne 'Installed') {
        if ($details -and (Test-Path $details)) { Get-Content -Tail 8 $details }
        throw 'Japanese Basic Typing is unavailable'
    }
    $original = Get-WinUserLanguageList
    $previous = Get-WinDefaultInputMethodOverride
    $trial = Get-WinUserLanguageList
    $trial.Add('ja-JP')
    try {
        Set-WinUserLanguageList -LanguageList $trial -Force
        $methods = Get-WinUserLanguageList
        $methods | Format-Table LanguageTag,InputMethodTips
        # Ask text services to start new windows with the registered TSF
        # profile. A bare Japanese keyboard has the same Win32 language ID.
        $tip = @(foreach ($language in $methods) {
            foreach ($method in $language.InputMethodTips) {
                if ($method -like '0411:{*') { $method }
            }
        })[0]
        if (!$tip) { throw 'No registered Japanese input processor' }
        Set-WinDefaultInputMethodOverride -InputTip $tip
        # The text services monitor observes language changes for this desktop.
        if (!(Get-Process -Name ctfmon -ErrorAction SilentlyContinue)) {
            Start-Process (Join-Path $env:WINDIR 'System32/ctfmon.exe')
        }
        $probe = Join-Path $folder 'cjk-probe'
        python -S scripts/python_native_ime_capture.py @launch --layout japanese `
          --output-dir "$probe" --manifest "$probe/trace.json" --source-revision $env:GITHUB_SHA
        if ($LASTEXITCODE -ne 0) { throw 'Japanese composition was not verified on this host' }
    } finally {
        if ($previous.InputMethodTip) {
            Set-WinDefaultInputMethodOverride -InputTip $previous.InputMethodTip
        } else {
            Set-WinDefaultInputMethodOverride
        }
        Set-WinUserLanguageList -LanguageList $original -Force
    }
}
