# Packs plaa for the Microsoft Store: one .msixbundle from the portable zips of x64 and ARM64.
param(
    [Parameter(Mandatory)] [string] $Zips,
    [Parameter(Mandatory)] [string] $Out,
    [Parameter(Mandatory)] [string] $Name,
    [Parameter(Mandatory)] [string] $Publisher,
    [string] $PublisherName = 'Scramble Tools LLC',
    [string] $DisplayName = 'plaa'
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version] $_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'no Windows SDK' }
$makeappx = $sdk.FullName
$makepri = Join-Path $sdk.DirectoryName 'makepri.exe'
$work = Join-Path ([System.IO.Path]::GetTempPath()) "plaa-store-$PID"
New-Item -ItemType Directory -Force $Out, "$work\packages" | Out-Null

foreach ($arch in 'x64', 'arm64') {
    $zip = @(Get-ChildItem $Zips -Recurse -Filter "plaa-*-$arch-windows.zip")
    if ($zip.Count -ne 1) { throw "$($zip.Count) zips for $arch in $Zips" }
    $version = [version] ($zip[0].Name -replace "^plaa-(.*)-$arch-windows\.zip$", '$1')
    # The Store refuses a first number of 0, so a build before 1.0 takes 1, only to be tested.
    $storeVersion = "$([Math]::Max(1, $version.Major)).$($version.Minor).$($version.Build).0"
    $files = "$work\$arch"
    Expand-Archive $zip[0].FullName $files
    Copy-Item -Recurse "$here\assets" "$files\assets"
    $manifest = Get-Content -Raw "$here\AppxManifest.xml"
    $values = @{ NAME = $Name; PUBLISHER = $Publisher; VERSION = $storeVersion; ARCH = $arch; PUBLISHERNAME = $PublisherName; DISPLAYNAME = $DisplayName }
    foreach ($value in $values.GetEnumerator()) {
        $manifest = $manifest.Replace("@$($value.Key)@", [System.Security.SecurityElement]::Escape($value.Value))
    }
    [System.IO.File]::WriteAllText("$files\AppxManifest.xml", $manifest)
    & $makepri createconfig /cf "$work\$arch.xml" /dq en-US /pv 10.0.0 /o | Out-Null
    if ($LASTEXITCODE) { throw 'makepri createconfig failed' }
    # Keeps all sizes in the one package, which else would need resource packages.
    $config = [xml] (Get-Content -Raw "$work\$arch.xml")
    $packaging = $config.SelectSingleNode('//packaging')
    if ($packaging) { $packaging.ParentNode.RemoveChild($packaging) | Out-Null }
    $config.Save("$work\$arch.xml")
    & $makepri new /pr $files /cf "$work\$arch.xml" /mn "$files\AppxManifest.xml" /of "$files\resources.pri" /o | Out-Null
    if ($LASTEXITCODE) { throw 'makepri new failed' }
    & $makeappx pack /o /d $files /p "$work\packages\plaa-$version-$arch.msix" | Select-Object -Last 3
    if ($LASTEXITCODE) { throw "makeappx failed for $arch" }
}
& $makeappx bundle /o /bv $storeVersion /d "$work\packages" /p "$Out\plaa-$version-store.msixbundle" | Select-Object -Last 3
if ($LASTEXITCODE) { throw 'makeappx bundle failed' }
Remove-Item -Recurse -Force $work
Get-ChildItem $Out
