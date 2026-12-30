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

$alias = "$env:LOCALAPPDATA\Microsoft\WindowsApps\plaa.exe"
$run = Start-Process $alias -ArgumentList '--version' -PassThru -Wait -NoNewWindow -RedirectStandardOutput version.txt
$version = Get-Content -Raw version.txt
Write-Host $version
if ($run.ExitCode -ne 0) { Fail "plaa --version ended with $($run.ExitCode)" }
if ($version -notmatch ', Microsoft Store') { Fail 'plaa does not see that it is the Store''s copy, so its own updates would be on' }

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Activation {
    [ComImport, Guid("2e941141-7f97-4756-ba1d-9decde894a3d"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IManager {
        int ActivateApplication([MarshalAs(UnmanagedType.LPWStr)] string id, [MarshalAs(UnmanagedType.LPWStr)] string arguments, int options, out uint process);
        int ActivateForFile([MarshalAs(UnmanagedType.LPWStr)] string id, IntPtr items, [MarshalAs(UnmanagedType.LPWStr)] string verb, out uint process);
    }
    [ComImport, Guid("45BA127D-10A8-46EA-8AB7-56EA9078943C")] class Manager { }
    [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
    static extern void SHCreateItemFromParsingName(string path, IntPtr context, ref Guid iid, out IntPtr item);
    [DllImport("shell32.dll", PreserveSig = false)]
    static extern void SHCreateShellItemArrayFromShellItem(IntPtr item, ref Guid iid, out IntPtr items);
    public static uint Start(string id) {
        uint process;
        Marshal.ThrowExceptionForHR(((IManager)new Manager()).ActivateApplication(id, null, 2, out process));
        return process;
    }
    public static uint Open(string id, string path) {
        Guid itemId = new Guid("43826d1e-e718-42ee-bc55-a1e261c37bfe"), arrayId = new Guid("b63ea76d-1f85-456f-a19c-48159efa858b");
        IntPtr item, items;
        SHCreateItemFromParsingName(path, IntPtr.Zero, ref itemId, out item);
        SHCreateShellItemArrayFromShellItem(item, ref arrayId, out items);
        uint process;
        Marshal.ThrowExceptionForHR(((IManager)new Manager()).ActivateForFile(id, items, "open", out process));
        return process;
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
[Activation]::Start($id) | Out-Null
$process = Wait-Title 'plaa'
Start-Sleep 5
if ($process.HasExited) { Fail 'plaa quit after opening its window' }
if (-not $process.Path.StartsWith($package.InstallLocation)) { Fail "plaa runs from $($process.Path)" }
Write-Host 'the window opened'
Stop-Process -Id $process.Id
$process.WaitForExit()
[Activation]::Open($id, $clip) | Out-Null
$process = Wait-Title 'test-clip.webm'
Write-Host 'the file opened'
Stop-Process -Id $process.Id
$process.WaitForExit()

powershell -NoProfile -Command "Get-AppxPackage '$Name' | Remove-AppxPackage"
if (Test-Path $alias) { Fail "uninstalling left $alias" }
Write-Host 'Passed'
