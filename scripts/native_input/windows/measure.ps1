param([Parameter(Mandatory)][string]$Experiment)
$ErrorActionPreference = 'Stop'
$env:PYTHONPATH = (Resolve-Path scripts).Path
& "$PSScriptRoot/session.ps1" -Exercise {
    python -B -S scripts/native_input/windows/measure.py $Experiment
    if ($LASTEXITCODE -notin 0,2) { throw "Inconclusive profile $Experiment" }
}
# The comparison step validates the output for each profile.
exit 0
