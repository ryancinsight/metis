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
    # The input DLL and the TIP can both be registered while the Japanese
    # typing resources are missing. Microsoft's Server 2025 Languages and
    # Optional Features image contains a single Basic Japanese CAB. Fetch
    # only its UDF data extent. See design.md for provenance and offsets.
    $name = 'Language.Basic~~~ja-JP~0.0.1.0'
    $capability = Get-WindowsCapability -Online -Name $name
    if ($capability.State -ne 'Installed') {
        if ((Get-CimInstance Win32_OperatingSystem).BuildNumber -ne '26100') {
            throw 'The Japanese Basic Typing package requires Windows build 26100'
        }
        $source = 'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1.240331-1435.ge_release_amd64fre_SERVER_LOF_PACKAGES_OEM.iso'
        $package = Join-Path $env:RUNNER_TEMP 'Microsoft-Windows-LanguageFeatures-Basic-ja-jp-Package~31bf3856ad364e35~amd64~~.cab'
        $length = 60590466
        $start = 354757 * 2048
        $range = "$start-$($start + $length - 1)"
        curl.exe --silent --show-error --fail --max-time 60 --retry 1 --max-filesize $length --range $range --output $package $source
        if ($LASTEXITCODE -ne 0 -or (Get-Item $package).Length -ne $length -or
            (Get-FileHash -Algorithm SHA256 $package).Hash -ne '1E2F24108E78DA689D1A7607110E9C5BD564EC35119BA5E5B754CB8E059A385A') {
            throw 'Japanese Basic Typing package failed verification'
        }
        Add-WindowsPackage -Online -NoRestart -PackagePath $package | Format-Table Online,RestartNeeded
    }
    $installed = Get-WindowsCapability -Online -Name $name
    $installed | Format-Table Name,State
    if ($installed.State -ne 'Installed') { throw 'Japanese Basic Typing is unavailable' }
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
