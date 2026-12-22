# Build a standalone, no_std Android cdylib without system or NDK library dependencies.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Manifest,
    [Parameter(Mandatory)][ValidatePattern('^[a-z_][a-z0-9_]*$')][string]$Library,
    [Parameter(Mandatory)][string]$OutputDirectory
)
$ErrorActionPreference = "Stop"
$targets = [ordered]@{
    "arm64-v8a" = "aarch64-linux-android"
    "armeabi-v7a" = "armv7-linux-androideabi"
    "x86_64" = "x86_64-linux-android"
    "x86" = "i686-linux-android"
}
$out = Join-Path $OutputDirectory "cargo"
$name = "lib$Library.so"
$prior = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = "-C linker=rust-lld -C linker-flavor=ld.lld -C link-arg=-z -C link-arg=max-page-size=16384 -C link-arg=-soname -C link-arg=$name -C link-arg=--no-undefined"
    foreach ($abi in $targets.Keys) {
        $arch = $targets[$abi]
        & cargo build --locked --release --offline --target $arch --target-dir $out --manifest-path $Manifest
        if ($LASTEXITCODE -ne 0) { throw "Cannot build $arch. Check rustup target list --installed." }
        $lib = Join-Path $OutputDirectory "lib/$abi"
        New-Item -ItemType Directory -Force -Path $lib | Out-Null
        Copy-Item -LiteralPath (Join-Path $out "$arch/release/$name") -Destination $lib
    }
} finally { $env:RUSTFLAGS = $prior }
