# Observe the hosted input service with the system's own Win32 edit control.
# This cannot substitute for the production form's input or state checks.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Disposable desktop required' }
Add-Type -AssemblyName System.Windows.Forms
$form = [System.Windows.Forms.Form]::new()
$field = [System.Windows.Forms.TextBox]::new()
# The keyboard target is the child edit. Make it the form's content so
# the same foreground helper as the production capture can identify it.
$field.Multiline = $true
$field.Dock = [System.Windows.Forms.DockStyle]::Fill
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
    $edit = $field.Handle.ToInt64()
    $script = "from native_input.windows.focus import focus_window; from python_native_ime_host import ascii_keys,send_physical_keys,IME_LAYOUTS; hkl,active,target=focus_window($root); assert active and target==$edit and hkl==$layout; fixture=IME_LAYOUTS['japanese']; send_physical_keys(ascii_keys(fixture['keys'])+fixture['commit_keys'],hkl)"
    # Pump the form while the input process asks it to accept focus.
    $driver = Start-Process python -NoNewWindow -PassThru -ArgumentList "-S -c `"$script`""
    # Retain the process handle for ExitCode on Windows PowerShell.
    $null = $driver.Handle
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    while (!$driver.HasExited) {
        [System.Windows.Forms.Application]::DoEvents()
        if ([DateTime]::UtcNow -ge $deadline) {
            $driver.Kill()
            throw 'Reference key input timed out'
        }
        Start-Sleep -Milliseconds 10
    }
    $driver.WaitForExit()
    if ($driver.ExitCode -ne 0) { throw 'Reference key input failed' }
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        [System.Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 50
    } until ($field.TextLength -ge 5 -or [DateTime]::UtcNow -ge $deadline)
    $value = $field.Text.TrimEnd([char[]](10,13))
    $expected = -join [char[]](0x3053,0x3093,0x306B,0x3061,0x306F)
    Write-Host "System edit exact Japanese commit: $($value -ceq $expected), literal keys: $($value -ceq 'konnichiha'), length $($value.Length)"
} finally {
    $form.Dispose()
}
