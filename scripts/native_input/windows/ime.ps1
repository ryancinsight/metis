# Probe the native-only executable on a disposable Windows runner.
$ErrorActionPreference = 'Stop'
$folder = New-Item -ItemType Directory -Force output/native-input
$launch = @('--command', 'target/debug/metis-app.exe', '--argument=--metis-native-window',
            '--argument=60', '--argument=2', '--argument=0.2')
Get-WinUserLanguageList | Select-Object LanguageTag,InputMethodTips | ConvertTo-Json
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Requires a disposable desktop' }
$language = Get-WindowsCapability -Online -Name 'Language.Basic~~~ja-JP*'
$language | Select-Object Name,State
if ($language.State -eq 'NotPresent') {
    try {
        Add-WindowsCapability -Online -Name $language.Name -ErrorAction Stop | Select-Object RestartNeeded
    } catch {
        Write-Warning "Japanese language pack provisioning failed. Testing available input methods. $_"
    }
}
if ((Get-WindowsCapability -Online -Name 'Language.Basic~~~ja-JP*').State -eq 'Installed') {
    $languages = Get-WinUserLanguageList
    if ($languages.LanguageTag -notcontains 'ja-JP') {
        $languages.Add('ja-JP')
        Set-WinUserLanguageList -LanguageList $languages -Force
    }
}
python -S scripts/python_native_ime_capture.py @launch --layout japanese `
  --output-dir "$folder/ime" --manifest "$folder/ime.json" --source-revision $env:GITHUB_SHA
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
