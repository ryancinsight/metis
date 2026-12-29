# Exercise the previous Microsoft Japanese IME on the disposable Server
# desktop. Set only the profile preference, before the first activation.
param([ValidateSet('reference','package')][string]$Control)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:RUNNER_OS -ne 'Windows' -or $env:GITHUB_EVENT_NAME -ne 'workflow_dispatch') {
    throw 'Requires a manually dispatched GitHub-hosted Windows desktop'
}
$key = 'Software\Microsoft\Input\TSF\Tsf3Override\{03b5835f-f03c-411b-9ce2-aa23e1171e36}'
$name = 'NoTsf3Override2'
$profile = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($key)
try {
    $saved = $profile.GetValue($name)
    if ($null -ne $saved -and $profile.GetValueKind($name) -ne 'DWord') {
        throw 'Unexpected Japanese input mode preference type'
    }
    try {
        $profile.SetValue($name, 1, [Microsoft.Win32.RegistryValueKind]::DWord)
        if ($profile.GetValue($name) -ne 1) { throw 'Cannot request the previous Japanese IME' }
        Write-Host 'Requested the previous Microsoft Japanese IME for this hosted account'
        if ($Control) {
            & "$PSScriptRoot/package/capture.ps1" -Control $Control
        } else {
            & "$PSScriptRoot/ime.ps1"
        }
        if ($LASTEXITCODE -ne 0) { throw "Windows input test failed ($LASTEXITCODE)" }
    } finally {
        if ($null -eq $saved) {
            $profile.DeleteValue($name, $false)
        } else {
            $profile.SetValue($name, $saved, [Microsoft.Win32.RegistryValueKind]::DWord)
        }
        if ($profile.GetValue($name) -ne $saved) { throw 'Input preference restoration failed' }
        Write-Host 'Restored the hosted account input preference'
    }
} finally {
    $profile.Dispose()
}
