# Run only inside the profile lifetime owned by capture.ps1.
param([Parameter(Mandatory)][ValidateSet('reference','package')][string]$Control)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:GITHUB_ACTIONS -ne 'true' -or
    $env:RUNNER_OS -ne 'Windows') { throw 'Disposable Windows desktop required' }
$env:PYTHONIOENCODING = 'utf-8'
if ($Control -eq 'reference') {
    Push-Location control-source
    try {
        $env:PYTHONPATH = (Resolve-Path scripts).Path
        powershell.exe -NoProfile -STA -File ./scripts/native_input/windows/reference.ps1 -RequireJapanese
        $result = $LASTEXITCODE
        Write-Host "Independent Japanese edit exit $result"
    } finally {
        Pop-Location
    }
} else {
    Push-Location output/ime/package
    try {
        python -I -B -S verify.py --capture
        $result = $LASTEXITCODE
        Write-Host "Packaged capture exit $result"
    } finally {
        Pop-Location
    }
}
if ($result -ne 0) { throw "Japanese input unverified in $Control (exit $result)" }
