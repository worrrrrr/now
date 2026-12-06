# Refresh the bundled GeoNames cities15000 dataset.
# Source: https://download.geonames.org/export/dump/cities15000.zip
# License: CC BY 4.0, attribution to GeoNames.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$tmp = Join-Path $root '.artifacts\geonames'
$zip = Join-Path $tmp 'cities15000.zip'
$txt = Join-Path $tmp 'cities15000.txt'
$outDir = Join-Path $root 'crates\geo\data'
$out = Join-Path $outDir 'cities15000.txt.gz'

New-Item -ItemType Directory -Force $tmp, $outDir | Out-Null
Invoke-WebRequest -Uri 'https://download.geonames.org/export/dump/cities15000.zip' -OutFile $zip
Expand-Archive -Path $zip -DestinationPath $tmp -Force

$source = [System.IO.File]::OpenRead($txt)
$target = [System.IO.File]::Create($out)
$gzip = New-Object System.IO.Compression.GZipStream($target, [System.IO.Compression.CompressionLevel]::Optimal)
$source.CopyTo($gzip)
$gzip.Dispose(); $source.Dispose(); $target.Dispose()

Write-Host "wrote $out ($((Get-Item $out).Length) bytes)"
