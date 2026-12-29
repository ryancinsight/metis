# Observe the hosted input service with the system's own Win32 edit control.
# This cannot substitute for the production form's input or state checks.
param([switch]$RequireJapanese)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Disposable desktop required' }
Add-Type -AssemblyName System.Windows.Forms
Add-Type -Path "$PSScriptRoot/reference.cs" -ReferencedAssemblies System,System.Windows.Forms,System.Drawing
$form = [System.Windows.Forms.Form]::new()
$field = [ObservedEdit]::new()
# The keyboard target is the child edit. Make it the form's content so
# the same foreground helper as the production capture can identify it.
$field.Multiline = $true
$field.Dock = [System.Windows.Forms.DockStyle]::Fill
$form.Controls.Add($field)
try {
    $japanese = [System.Windows.Forms.InputLanguage]::InstalledInputLanguages |
        Where-Object { $_.Culture.LCID -eq 0x0411 } | Select-Object -First 1
    if (!$japanese) { throw 'Japanese layout unavailable to the system edit' }
    $python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
    try {
        $value = $field.Exercise($form, $python, $japanese)
    } finally {
        Write-Host "System edit messages: $($field.Counts())"
    }
    $expected = -join [char[]](0x3053,0x3093,0x306B,0x3061,0x306F)
    $exact = [string]::Equals($value, $expected, [StringComparison]::Ordinal)
    $short = -join [char[]](0x3053,0x3093,0x3044,0x3061,0x306F)
    $missingN = [string]::Equals($value, $short, [StringComparison]::Ordinal)
    $literal = $value.TrimEnd([char[]](10,13)) -ceq 'konnnichiha'
    Write-Host "System edit exact Japanese commit: $exact, missing n: $missingN, literal keys: $literal, length $($value.Length)"
    # Report only Japanese IME module names from this reference process.
    $ime = (Get-Process -Id $PID).Modules | Where-Object ModuleName -Match '^imjp|^imejp'
    Write-Host "System edit Japanese IME modules: $($ime.ModuleName -join ',')"
    if ($RequireJapanese -and !$exact) {
        throw 'The system edit did not commit the exact Hiragana fixture'
    }
    $field.RequireTimelyExit()
} finally {
    $form.Dispose()
}
