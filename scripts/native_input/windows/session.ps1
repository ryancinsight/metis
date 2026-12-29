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
$trial = Get-WinUserLanguageList
$configured = [bool]($trial | Where-Object LanguageTag -in 'ja-JP','ja')
if (!$configured) { $trial.Insert(0, 'ja-JP') }
try {
    if (!$configured) { Set-WinUserLanguageList -LanguageList $trial -Force }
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
    # The monitor must be on the test desktop. A system process in a
    # different session cannot service this form.
    $inputServices = Get-Service -Name TextInputManagementService,TabletInputService -ErrorAction SilentlyContinue
    $inputServices | Format-Table Name,Status,StartType
    foreach ($service in $inputServices) {
        if ($service.StartType -ne 'Disabled' -and $service.Status -ne 'Running') {
            Start-Service -InputObject $service
        }
    }
    function Get-DesktopMonitor {
        Get-Process -Name ctfmon -ErrorAction SilentlyContinue | Where-Object SessionId -eq $session
    }
    if (!(Get-DesktopMonitor)) {
        Start-Process (Join-Path $env:WINDIR 'System32/ctfmon.exe')
    }
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    while (!(Get-DesktopMonitor) -and [DateTime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 100
    }
    Write-Host "Test session $session, local text service monitor: $([bool](Get-DesktopMonitor))"
    & "$PSScriptRoot/profile.ps1" -Tip $tip
    & $Exercise
} finally {
    if ($previous.InputMethodTip) {
        Set-WinDefaultInputMethodOverride -InputTip $previous.InputMethodTip
    } else {
        Set-WinDefaultInputMethodOverride
    }
    if (!$configured) { Set-WinUserLanguageList -LanguageList $original -Force }
}
