# Installs the Store bundle under a throwaway certificate, and checks that it runs as the Store's copy.
param(
    [Parameter(Mandatory)] [string] $Bundle,
    [Parameter(Mandatory)] [string] $Name,
    [Parameter(Mandatory)] [string] $Publisher
)
$ErrorActionPreference = 'Stop'
function Fail([string] $Text) { throw "FAIL: $Text" }
$clip = (Resolve-Path (Join-Path $PSScriptRoot '..\media\test-clip.webm')).Path

$certificate = New-SelfSignedCertificate -Type CodeSigningCert -Subject $Publisher -CertStoreLocation Cert:\CurrentUser\My
Export-Certificate -Cert $certificate -FilePath store.cer | Out-Null
Import-Certificate store.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
$signtool = (Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Select-Object -Last 1).FullName
& $signtool sign /fd SHA256 /sha1 $certificate.Thumbprint $Bundle
if ($LASTEXITCODE) { Fail 'the bundle could not be signed' }
Import-Module Appx -UseWindowsPowerShell -WarningAction SilentlyContinue -ErrorAction SilentlyContinue
powershell -NoProfile -Command "Add-AppxPackage '$((Resolve-Path $Bundle).Path)'"
if ($LASTEXITCODE) { Fail 'the bundle did not install' }
$package = powershell -NoProfile -Command "Get-AppxPackage '$Name' | Select-Object PackageFamilyName, InstallLocation, Version, Architecture | ConvertTo-Json" | ConvertFrom-Json
if (-not $package) { Fail 'the package is not installed' }
Write-Host "$($package.PackageFamilyName) $($package.Version) in $($package.InstallLocation)"
$licenses = @(Get-ChildItem $package.InstallLocation -Recurse -Filter 'THIRD-PARTY*')
if ($licenses.Count -ne 3) { Fail "it carries $($licenses.Count) of the 3 third-party license files" }

$alias = "$env:LOCALAPPDATA\Microsoft\WindowsApps\plaa.exe"
$run = Start-Process $alias -ArgumentList '--version' -PassThru -Wait -NoNewWindow -RedirectStandardOutput version.txt
$version = Get-Content -Raw version.txt
Write-Host $version
if ($run.ExitCode -ne 0) { Fail "plaa --version ended with $($run.ExitCode)" }
if ($version -notmatch ', Microsoft Store') { Fail 'plaa does not see that it is the Store''s copy, so its own updates would be on' }

Add-Type @"
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class Shell {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Info {
        public int size; public uint mask; public IntPtr window; public string verb, file, parameters, directory; public int show;
        public IntPtr instance, list; public string type; public IntPtr key; public uint hotKey; public IntPtr icon, process;
    }
    [DllImport("shell32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool ShellExecuteExW(ref Info info);
    public static void Open(string file, string type) {
        var info = new Info { mask = 0x101, verb = "open", file = file, type = type, show = 1 };
        info.size = Marshal.SizeOf(typeof(Info));
        if (!ShellExecuteExW(ref info)) throw new Win32Exception(Marshal.GetLastWin32Error());
    }
}
"@
function Wait-Title([string] $Title) {
    for ($wait = 0; $wait -lt 80; $wait++) {
        Start-Sleep -Milliseconds 500
        $found = Get-Process plaa -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -eq $Title }
        if ($found) { return $found }
    }
    Get-Process plaa -ErrorAction SilentlyContinue | Format-Table Id, MainWindowTitle, Path | Out-Host
    Fail "no window titled '$Title'"
}
$id = "$($package.PackageFamilyName)!plaa"
Start-Process "shell:AppsFolder\$id"
$process = Wait-Title 'plaa'
Start-Sleep 5
if ($process.HasExited) { Fail 'plaa quit after opening its window' }
if (-not $process.Path.StartsWith($package.InstallLocation)) { Fail "plaa runs from $($process.Path)" }
Write-Host 'the window opened'
Stop-Process -Id $process.Id
$process.WaitForExit()
$types = (Get-Item 'Registry::HKEY_CLASSES_ROOT\.webm\OpenWithProgids').GetValueNames() | Where-Object { $_ -like 'AppX*' }
$type = $types | Where-Object { (reg query "HKCR\$_" /s | Out-String).Contains($package.PackageFamilyName) } | Select-Object -First 1
if (-not $type) {
    $types | ForEach-Object { reg query "HKCR\$_" /s | Out-Host }
    Fail "Open With for .webm offers $types, none of them plaa"
}
[Shell]::Open($clip, $type)
$process = Wait-Title 'test-clip.webm'
Write-Host 'the file opened'
Stop-Process -Id $process.Id
$process.WaitForExit()

powershell -NoProfile -Command "Get-AppxPackage '$Name' | Remove-AppxPackage"
if (Test-Path $alias) { Fail "uninstalling left $alias" }
Write-Host 'Passed'
