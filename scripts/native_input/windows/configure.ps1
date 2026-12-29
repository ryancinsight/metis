# Set up the installed profile before handing input to the test process.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:RUNNER_OS -ne 'Windows') { throw 'Disposable Windows desktop required' }
$session = [System.Diagnostics.Process]::GetCurrentProcess().SessionId
if (![Environment]::UserInteractive -or $session -eq 0) { throw 'No interactive Windows session' }
$trial = Get-WinUserLanguageList
$configured = [bool]($trial | Where-Object LanguageTag -in 'ja-JP','ja')
if (!$configured) { $trial.Add('ja-JP') }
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
if ($env:METIS_INPUT_SETUP -ne 'local') {
    Set-WinDefaultInputMethodOverride -InputTip $tip
}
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
if ($env:METIS_INPUT_SETUP -eq 'local') {
    # Register both profiles but let each focused control select its
    # language. Keep the existing English session default throughout.
    if ($methods[0].InputMethodTips[0] -ne '0409:00000409' -or
        $tip -ne '0411:{03B5835F-F03C-411B-9CE2-AA23E1171E36}{A76C93D9-5523-4E90-AAFA-4DB112F9AC76}') {
        throw 'Expected English (US) first and Microsoft Japanese registered'
    }
    Write-Host 'Using control-local input switching without a session activation'
} else {
    & "$PSScriptRoot/profile.ps1" -Tip $tip
}
