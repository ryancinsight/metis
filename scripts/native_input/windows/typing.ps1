# The component installation can run while Rust builds. Do not change the
# active keyboard or language list until the verification process starts.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Requires a disposable desktop' }
# The input DLL and the TIP can both be registered while the Japanese
# typing resources are missing. Microsoft's Server 2025 Languages and
# Optional Features image contains a single Basic Japanese CAB. Fetch
# only its UDF data extent. See design.md for provenance and offsets.
$name = 'Language.Basic~~~ja-JP~0.0.1.0'
$capability = Get-WindowsCapability -Online -Name $name
if ($capability.State -ne 'Installed') {
    if ((Get-CimInstance Win32_OperatingSystem).BuildNumber -ne '26100') {
        throw 'The Japanese Basic Typing package requires Windows build 26100'
    }
    $source = 'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1.240331-1435.ge_release_amd64fre_SERVER_LOF_PACKAGES_OEM.iso'
    $media = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP 'metis-ja-source')
    $package = Join-Path $media.FullName 'Microsoft-Windows-LanguageFeatures-Basic-ja-jp-Package~31bf3856ad364e35~amd64~~.cab'
    $length = 60590466
    $start = 354757 * 2048
    $range = "$start-$($start + $length - 1)"
    curl.exe --silent --show-error --fail --max-time 60 --retry 1 --max-filesize $length --range $range --output $package $source
    if ($LASTEXITCODE -ne 0 -or (Get-Item $package).Length -ne $length -or
        (Get-FileHash -Algorithm SHA256 $package).Hash -ne '1E2F24108E78DA689D1A7607110E9C5BD564EC35119BA5E5B754CB8E059A385A') {
        throw 'Japanese Basic Typing package failed verification'
    }
    Write-Host "Verified Japanese typing package ($length bytes). Starting DISM."
    $log = Join-Path $env:RUNNER_TEMP 'metis-typing.log'
    # The capability query above may still own the default DISM log while
    # the standalone servicing process starts. Give it a separate file.
    $details = Join-Path $media.FullName 'servicing.log'
    $argsDism = @('/Online','/Add-Capability',"/CapabilityName:$name",
        "/Source:`"$($media.FullName)`"","/LogPath:`"$details`"",'/LimitAccess','/NoRestart')
    $installer = Start-Process -FilePath (Join-Path $env:WINDIR 'System32/dism.exe') `
        -ArgumentList $argsDism -PassThru -RedirectStandardOutput $log `
        -RedirectStandardError "$log.err" -WindowStyle Hidden
    "METIS_TYPING_PROCESS=$($installer.Id)" | Out-File -FilePath $env:GITHUB_ENV -Encoding utf8 -Append
}
