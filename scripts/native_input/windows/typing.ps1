param([switch]$BasicOnly)
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'Requires a disposable desktop' }
# FOD cabinets are tied to the servicing build. Never mix releases.
switch ((Get-CimInstance Win32_OperatingSystem).BuildNumber) {
    '20348' {
        $source = 'https://software-static.download.prss.microsoft.com/pr/download/20348.1.210507-1500.fe_release_amd64fre_SERVER_LOF_PACKAGES_OEM.iso'
        $languageCab = @(2161259, 54130307, 'CB4A3BBF0D037E88DE6CCF77535D4D27979E07F02F6C41052FE8FAA5728D03EC')
        $typingCab = @(251751, 60271171, 'E549520135D7E0BD7BB0BE240A954CFE630D81DFF14ECFE14533B7A631525C3F')
    }
    '26100' {
        $source = 'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1.240331-1435.ge_release_amd64fre_SERVER_LOF_PACKAGES_OEM.iso'
        $languageCab = @(2462394, 57264757, '93B75570B55F7BCBE818972794A0DBC626F69FD9960A36E492D6AA5B957A66E8')
        $typingCab = @(354757, 60590466, '1E2F24108E78DA689D1A7607110E9C5BD564EC35119BA5E5B754CB8E059A385A')
    }
    default { throw 'Unsupported Server servicing build' }
}
$media = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP 'metis-ja-source')
function Get-LanguageCabinet([string]$file, [long]$block, [long]$length, [string]$digest) {
    $package = Join-Path $media.FullName $file
    $start = $block * 2048L
    $range = "$start-$($start + $length - 1)"
    curl.exe --silent --show-error --fail --max-time 60 --retry 1 --max-filesize $length --range $range --output $package $source
    if ($LASTEXITCODE -ne 0 -or (Get-Item $package).Length -ne $length -or
        (Get-FileHash -Algorithm SHA256 $package).Hash -ne $digest) {
        throw "$file failed verification"
    }
    Write-Host "Verified $file ($length bytes)"
    return $package
}
$pack = 'Microsoft-Windows-Server-Language-Pack_x64_ja-jp.cab'
if ($BasicOnly) {
    if (Test-Path 'HKLM:\SYSTEM\CurrentControlSet\Control\MUI\UILanguages\ja-JP') {
        throw 'Cannot isolate Basic Typing on an image with Japanese display resources'
    }
    Write-Host 'Installing only Basic Typing, retaining the image display language'
} elseif (!(Test-Path 'HKLM:\SYSTEM\CurrentControlSet\Control\MUI\UILanguages\ja-JP')) {
    $cab = Get-LanguageCabinet $pack @languageCab
    Add-WindowsPackage -Online -NoRestart -PackagePath $cab -ErrorAction Stop | Format-Table Online,RestartNeeded
}
$name = 'Language.Basic~~~ja-JP~0.0.1.0'
$capability = Get-WindowsCapability -Online -Name $name
if ($capability.State -ne 'Installed') {
    $basic = 'Microsoft-Windows-LanguageFeatures-Basic-ja-jp-Package~31bf3856ad364e35~amd64~~.cab'
    $null = Get-LanguageCabinet $basic @typingCab
    $details = Join-Path $media.FullName 'servicing.log'
    try {
        Add-WindowsCapability -Name $name -Online -Source $media.FullName -LimitAccess -LogPath $details `
            -ErrorAction Stop | Format-Table Online,RestartNeeded
    } finally {
        if (Test-Path $details) { Get-Content -Tail 8 $details }
    }
}
$installed = Get-WindowsCapability -Online -Name $name
$installed | Format-Table Name,State
if ($installed.State -ne 'Installed') { throw 'Japanese Basic Typing is unavailable' }
