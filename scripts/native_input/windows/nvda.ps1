# The exact portable NVDA release is confined to this disposable runner.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Disposable desktop required' }
$temp = Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString())
New-Item -ItemType Directory $temp | Out-Null
$installer = Join-Path $temp 'nvda_2026.3.exe'
$portable = Join-Path $temp 'reader'
$log = Join-Path $temp 'nvda.log'
Invoke-WebRequest -Uri 'https://github.com/nvaccess/nvda/releases/download/release-2026.3/nvda_2026.3.exe' -OutFile $installer
if ((Get-FileHash -Algorithm SHA256 $installer).Hash -ne 'A8A87CB823DA0C62CFBAE4A444AE5AE238D54DC82AD6D46D3FDB3FEF082799B2') {
    throw 'NVDA release digest mismatch'
}
$setup = Start-Process -Wait -PassThru $installer -ArgumentList '--create-portable-silent', "--portable-path=`"$portable`""
if ($setup.ExitCode -ne 0) { throw "NVDA setup failed $($setup.ExitCode)" }
$exe = Join-Path $portable 'nvda.exe'
$reader = Start-Process -PassThru $exe -ArgumentList '--no-sr-flag','--minimal','--disable-addons','--log-level=12',"--log-file=`"$log`""
try {
    $deadline = [DateTime]::UtcNow.AddSeconds(30)
    while (!(Test-Path $log) -or !(Select-String -Quiet -Path $log -Pattern 'NVDA initialized')) {
        if ([DateTime]::UtcNow -ge $deadline -or $reader.HasExited) { throw 'NVDA initialization failed' }
        Start-Sleep -Milliseconds 100
    }
    $env:PYTHONPATH = (Resolve-Path scripts).Path
    python -S -m native_input.reader target/debug/examples/native_form.exe $log
    if ($LASTEXITCODE -ne 0) { throw 'NVDA traversal failed' }
} finally {
    if (!$reader.HasExited) {
        Start-Process -FilePath $exe -ArgumentList '--quit' -Wait
        if (!$reader.WaitForExit(10000)) { Stop-Process -Id $reader.Id -Force; $reader.WaitForExit() }
    }
    Remove-Item -LiteralPath $temp -Recurse -Force
}
