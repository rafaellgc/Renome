# Builds Renome's MSIX package for the Microsoft Store from a finished
# build (renome.exe and renome-cli.exe side by side, as Tauri leaves them in
# target\release with tauri.cli.conf.json).
#
#   .\build.ps1 -Bin ..\..\..\target\release -Out Renome.msix
#       the package to upload in Partner Center (unsigned: the Store signs it)
#   .\build.ps1 -Bin ... -Register
#       installs the folder for a test, without packing or signing
#       (needs Windows' Developer Mode); Remove-AppxPackage takes it out
#
# The identity comes from identity.json beside this script, copied from
# Partner Center (Product management > Product identity); the version from
# src-tauri\tauri.conf.json, with a fourth number 0 as the Store requires.
param(
    [Parameter(Mandatory = $true)][string]$Bin,
    [string]$Out = "Renome.msix",
    [switch]$Register
)
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot

$identity = Get-Content (Join-Path $here "identity.json") -Raw | ConvertFrom-Json
$conf = Get-Content (Join-Path $here "..\..\tauri.conf.json") -Raw | ConvertFrom-Json
$version = "$($conf.version).0"

$stage = Join-Path ([IO.Path]::GetTempPath()) "renome-msix"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage | Out-Null
foreach ($exe in "renome.exe", "renome-cli.exe") {
    $from = Join-Path $Bin $exe
    if (-not (Test-Path $from)) { throw "Missing $from" }
    Copy-Item $from $stage
}
Copy-Item (Join-Path $here "Assets") $stage -Recurse

$manifest = (Get-Content (Join-Path $here "AppxManifest.xml") -Raw).
    Replace("@NAME@", $identity.name).
    Replace("@PUBLISHER@", $identity.publisher).
    Replace("@PUBLISHER_DISPLAY@", $identity.publisherDisplayName).
    Replace("@VERSION@", $version)
if ($manifest -match "@[A-Z_]+@") { throw "Unfilled value in the manifest: $($Matches[0])" }
[IO.File]::WriteAllText((Join-Path $stage "AppxManifest.xml"), $manifest, [Text.UTF8Encoding]::new($false))

if ($Register) {
    Add-AppxPackage -Register (Join-Path $stage "AppxManifest.xml")
    Write-Host "Registered Renome $version from $stage"
    return
}

$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1
if (-not $makeappx) { throw "makeappx.exe not found (Windows SDK)" }
& $makeappx.FullName pack /d $stage /p $Out /o
if ($LASTEXITCODE -ne 0) { throw "makeappx failed ($LASTEXITCODE)" }
Write-Host "Made $Out (Renome $version)"
