# Build an unsigned MSIX using an explicit package identity. No signing or publishing.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$IdentityName,
    [Parameter(Mandatory)][string]$Publisher,
    [Parameter(Mandatory)][string]$PublisherDisplayName,
    [string]$Binary,
    [string]$OutputDirectory,
    [ValidateSet('x64','arm64')][string]$Architecture = 'x64'
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../..").Path
if (-not $Binary) { $Binary = Join-Path $root 'tessera-grid-rs/target/release/tessera.exe' }
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $root 'dist/msix' }
$Binary = (Resolve-Path $Binary).Path
$bytes = [IO.File]::ReadAllBytes($Binary)
if ($bytes.Length -lt 64 -or $bytes[0] -ne 77 -or $bytes[1] -ne 90) { throw 'Expected a Windows PE executable' }
$offset = [BitConverter]::ToInt32($bytes, 60)
if ($offset -lt 0 -or $offset -gt ($bytes.Length - 6) -or [BitConverter]::ToUInt32($bytes,$offset) -ne 0x4550) { throw 'Invalid PE header' }
$machine = [BitConverter]::ToUInt16($bytes, $offset + 4)
$expected = if ($Architecture -eq 'x64') { 0x8664 } else { 0xAA64 }
if ($machine -ne $expected) { throw "Executable architecture does not match $Architecture" }
$toml = Get-Content (Join-Path $root 'tessera-grid-rs/Cargo.toml') -Raw
$version = [regex]::Match($toml, '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"').Groups[1].Value
if (-not $version) { throw 'Cannot derive version from Cargo.toml' }
$version = "$version.0"
$sdk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10/bin'
$hostArch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
$makeappx = Get-ChildItem $sdk -Directory | Sort-Object Name -Descending |
    ForEach-Object { Join-Path $_.FullName "$hostArch/MakeAppx.exe" } |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $makeappx) { throw 'Windows SDK MakeAppx.exe not found' }
$stage = Join-Path ([IO.Path]::GetTempPath()) ("tessera-msix-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path "$stage/Assets", $OutputDirectory -Force | Out-Null
try {
    Copy-Item $Binary "$stage/tessera.exe"
    Copy-Item (Join-Path $root 'LICENSE') "$stage/LICENSE.txt"
    Copy-Item (Join-Path $root 'docs/user-guide.md') "$stage/UserGuide.md"
    Add-Type -AssemblyName System.Drawing
    $src = [Drawing.Image]::FromFile((Join-Path $root 'snap/gui/tessera-grid.png'))
    try {
        foreach ($asset in @(@{Name='StoreLogo';Size=50},@{Name='Square44x44Logo';Size=44},@{Name='Square150x150Logo';Size=150})) {
            $bmp = New-Object Drawing.Bitmap($asset.Size,$asset.Size)
            $g = [Drawing.Graphics]::FromImage($bmp)
            try {
                $g.Clear([Drawing.Color]::Transparent)
                $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $g.DrawImage($src,0,0,$asset.Size,$asset.Size)
                $bmp.Save("$stage/Assets/$($asset.Name).png",[Drawing.Imaging.ImageFormat]::Png)
            } finally { $g.Dispose(); $bmp.Dispose() }
        }
    } finally { $src.Dispose() }
    $nameXml = [Security.SecurityElement]::Escape($IdentityName)
    $pubXml = [Security.SecurityElement]::Escape($Publisher)
    $displayXml = [Security.SecurityElement]::Escape($PublisherDisplayName)
    @"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name="$nameXml" Publisher="$pubXml" Version="$version" ProcessorArchitecture="$Architecture"/>
 <Properties>
  <DisplayName>TesseraGrid</DisplayName>
  <PublisherDisplayName>$displayXml</PublisherDisplayName>
  <Logo>Assets\StoreLogo.png</Logo>
 </Properties>
 <Dependencies>
  <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26100.0"/>
 </Dependencies>
 <Resources><Resource Language="en-us"/></Resources>
 <Applications>
  <Application Id="TesseraGrid" Executable="tessera.exe" EntryPoint="Windows.FullTrustApplication">
   <uap:VisualElements DisplayName="TesseraGrid" Description="Explore cellular automata." BackgroundColor="transparent"
    Square44x44Logo="Assets\Square44x44Logo.png" Square150x150Logo="Assets\Square150x150Logo.png"/>
  </Application>
 </Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@ | Set-Content "$stage/AppxManifest.xml" -Encoding utf8
    $output = Join-Path (Resolve-Path $OutputDirectory).Path "TesseraGrid-$version-$Architecture.msix"
    & $makeappx pack /d $stage /p $output /o
    if ($LASTEXITCODE -ne 0) { throw "MakeAppx failed ($LASTEXITCODE)" }
    Get-FileHash $output -Algorithm SHA256 | Format-List
} finally { Remove-Item $stage -Recurse -Force }
