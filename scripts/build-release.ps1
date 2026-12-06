# Build the Windows release artifacts into dist/.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' |
        Select-Object -First 1).Matches.Groups[1].Value
    cargo build --release -p now-cli -p now-desktop
    if ($LASTEXITCODE -ne 0) { throw 'cargo build --release failed' }

    $dist = Join-Path $root 'dist'
    $package = Join-Path $dist "now-$version-windows-x64"
    if (Test-Path $package) { Remove-Item -Recurse -Force $package }
    New-Item -ItemType Directory -Force $package | Out-Null

    Copy-Item target\release\now.exe $package
    Copy-Item target\release\now-desktop.exe $package
    Copy-Item README.md, LICENSE $package

    $zip = Join-Path $dist "now-$version-windows-x64.zip"
    if (Test-Path $zip) { Remove-Item -Force $zip }
    Compress-Archive -Path $package\* -DestinationPath $zip
    Write-Host "release $version -> $zip"
} finally {
    Pop-Location
}
