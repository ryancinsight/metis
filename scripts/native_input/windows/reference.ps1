# Diagnose a failed hosted edit against the system's own Win32 edit control.
# This cannot substitute for the production form's input or state checks.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Disposable desktop required' }
Add-Type -AssemblyName System.Windows.Forms
$form = [System.Windows.Forms.Form]::new()
$field = [System.Windows.Forms.TextBox]::new()
$form.Controls.Add($field)
try {
    $form.Show()
    $form.Activate()
    if (!$field.Focus()) { throw 'System edit did not get keyboard focus' }
    $japanese = [System.Windows.Forms.InputLanguage]::InstalledInputLanguages |
        Where-Object { $_.Culture.LCID -eq 0x0411 } | Select-Object -First 1
    if (!$japanese) { throw 'Japanese layout unavailable to the system edit' }
    [System.Windows.Forms.InputLanguage]::CurrentInputLanguage = $japanese
    $field.ImeMode = [System.Windows.Forms.ImeMode]::Hiragana
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        [System.Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 50
    } until ($field.ImeMode -eq 'Hiragana' -or [DateTime]::UtcNow -ge $deadline)
    $layout = [System.Windows.Forms.InputLanguage]::CurrentInputLanguage.Handle.ToInt64()
    $root = $form.Handle.ToInt64()
    Write-Host "System edit language $($layout -band 0xffff), mode $($field.ImeMode)"
    if (!$form.ContainsFocus) { throw 'System reference lost focus' }
    python -S -c "from native_input.windows.focus import require_foreground; from python_native_ime_host import ascii_keys,send_physical_keys,IME_LAYOUTS; require_foreground($root); fixture=IME_LAYOUTS['japanese']; send_physical_keys(ascii_keys(fixture['keys'])+fixture['commit_keys'],$layout)"
    if ($LASTEXITCODE -ne 0) { throw 'Reference key input failed' }
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        [System.Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 50
    } until ($field.Text -or [DateTime]::UtcNow -ge $deadline)
    $expected = -join [char[]](0x3053,0x3093,0x306B,0x3061,0x306F)
    Write-Host "System edit exact Japanese commit: $($field.Text -ceq $expected), literal keys: $($field.Text -ceq 'konnichiha')"
} finally {
    $form.Dispose()
}
