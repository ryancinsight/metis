param(
    [Parameter(Mandatory)][ValidateSet('open','hiragana','grave','kanji')][string]$ActivationCommand,
    [Parameter(Mandatory)][ValidateSet('default','switch')][string]$InitialLayout
)
$ErrorActionPreference = 'Stop'
& './scripts/native_input/windows/session.ps1' -Exercise {
    python -B -S scripts/native_input/windows/activation.py $ActivationCommand $InitialLayout
    if ($LASTEXITCODE) { throw "No exact commit for $ActivationCommand $InitialLayout" }
}
