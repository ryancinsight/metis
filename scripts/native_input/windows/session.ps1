# Limit profile changes to the lifetime of a hosted verification.
param([Parameter(Mandatory)][scriptblock]$Exercise)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:RUNNER_OS -ne 'Windows') { throw 'Disposable Windows desktop required' }
$session = [System.Diagnostics.Process]::GetCurrentProcess().SessionId
if (![Environment]::UserInteractive -or $session -eq 0) { throw 'No interactive Windows session' }
Write-Host "Interactive session $session, desktop shell present: $([bool](Get-Process explorer -ErrorAction SilentlyContinue | Where-Object SessionId -eq $session))"
$dll = Join-Path $env:WINDIR 'System32/InputMethod/CHS/ChsIME.exe'
$ja = Join-Path $env:WINDIR 'System32/InputMethod/JPN'
Write-Host "Japanese input component present: $(Test-Path $ja)"
Write-Host "Chinese input component present: $(Test-Path $dll)"
$original = Get-WinUserLanguageList
$previous = Get-WinDefaultInputMethodOverride
if ($env:METIS_INPUT_SETUP -eq 'local' -and $previous.InputMethodTip -and
    $previous.InputMethodTip -ne '0409:00000409') { throw 'Expected English (US) as the default' }
$configured = [bool]($original | Where-Object LanguageTag -in 'ja-JP','ja')
try {
    if ($env:METIS_INPUT_SETUP -eq 'separate') {
        # End the TSF client's COM apartment before testing other clients.
        powershell.exe -NoProfile -STA -File "$PSScriptRoot/configure.ps1"
        if ($LASTEXITCODE) { throw "Input setup exited with $LASTEXITCODE" }
        Write-Host 'The setup process exited before keyboard delivery'
    } else {
        & "$PSScriptRoot/configure.ps1"
    }
    & $Exercise
} finally {
    if ($env:METIS_INPUT_SETUP -ne 'local') {
        if ($previous.InputMethodTip) {
            Set-WinDefaultInputMethodOverride -InputTip $previous.InputMethodTip
        } else {
            Set-WinDefaultInputMethodOverride
        }
    }
    if (!$configured) { Set-WinUserLanguageList -LanguageList $original -Force }
    if ($env:METIS_INPUT_SETUP -eq 'local' -and
        (Get-WinDefaultInputMethodOverride).InputMethodTip -ne $previous.InputMethodTip) {
        throw 'Default input preference changed during local activation'
    }
}
