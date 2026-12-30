param([string] $Old, [string] $New)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Pointer {
  public struct POINT { public int X, Y; }
  public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, int data, IntPtr extra);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr window, ref POINT point);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr window, out RECT rect);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr window, int x, int y, int w, int h, bool paint);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
}
'@
[Pointer]::SetProcessDPIAware() | Out-Null
Add-Type -AssemblyName System.Windows.Forms
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
"screen $($screen.Width)x$($screen.Height)"
function Picture($name) {
  $all = New-Object Drawing.Bitmap $screen.Width, $screen.Height
  [Drawing.Graphics]::FromImage($all).CopyFromScreen(0, 0, 0, 0, $all.Size)
  $file = "$env:RUNNER_TEMP\$name.jpg"; $all.Save($file, [Drawing.Imaging.ImageFormat]::Jpeg)
  "$name, as a base64 JPEG:"; [Convert]::ToBase64String([IO.File]::ReadAllBytes($file), 'InsertLineBreaks'); ''
}
function Move-Pointer($x, $y) {
  $point = New-Object Pointer+POINT; $point.X = $x; $point.Y = $y
  [Pointer]::ClientToScreen($window, [ref] $point) | Out-Null
  [Pointer]::SetCursorPos($point.X, $point.Y) | Out-Null; Start-Sleep -Milliseconds 400
}
function Click($x, $y) {
  Move-Pointer $x $y
  [Pointer]::mouse_event(2, 0, 0, 0, 0); Start-Sleep -Milliseconds 100; [Pointer]::mouse_event(4, 0, 0, 0, 0); Start-Sleep 2
}
function Installed { (Get-Item $exe).VersionInfo.ProductVersion }
if ($Old -like '*.msi') {
  $run = Start-Process msiexec -Wait -PassThru -ArgumentList '/i', "`"$Old`"", '/qn'
  if ($run.ExitCode) { throw "msiexec: $($run.ExitCode)" }
  $exe = "$env:LOCALAPPDATA\Programs\plaa\plaa.exe"
  if (-not (Test-Path $exe)) { $exe = (Get-ChildItem "$env:LOCALAPPDATA\Programs", $env:ProgramFiles -Recurse -Filter plaa.exe | Select-Object -First 1).FullName }
} else {
  Expand-Archive $Old "$env:RUNNER_TEMP\zip"
  $exe = (Get-ChildItem "$env:RUNNER_TEMP\zip" -Recurse -Filter plaa.exe).FullName
}
function Version {
  Start-Process $exe -ArgumentList --version -Wait -NoNewWindow -RedirectStandardOutput "$env:RUNNER_TEMP\version.txt"
  Get-Content -Raw "$env:RUNNER_TEMP\version.txt"
}
"installed $exe"; Version
$log = "$env:TEMP\plaa-update\helper.log"; Remove-Item $log -ErrorAction Ignore
$plaa = Start-Process $exe -PassThru
foreach ($second in 1..60) { $plaa.Refresh(); if ($plaa.MainWindowTitle -eq 'plaa') { break }; Start-Sleep 1 }
$window = $plaa.MainWindowHandle; Start-Sleep 5
[Pointer]::MoveWindow($window, 0, 0, 1000, 720, $true) | Out-Null
[Pointer]::SetForegroundWindow($window) | Out-Null; Start-Sleep 3
$rect = New-Object Pointer+RECT; [Pointer]::GetClientRect($window, [ref] $rect) | Out-Null
$w = $rect.Right; $h = $rect.Bottom; "window ${w}x$h, $($plaa.MainWindowTitle)"
Click ($w - 28) 28
Click ($w / 2 + 96) 178
Move-Pointer ($w / 2) ($h / 2)
foreach ($turn in 1..30) { [Pointer]::mouse_event(0x800, 0, 0, -120, 0); Start-Sleep -Milliseconds 60 }
Start-Sleep 2; Picture 1-settings
Click ($w / 2 + 260) ($h - 195)
Start-Sleep 8; Picture 2-offered
Click ($w / 2 + 260) ($h - 195)
foreach ($second in 1..300) { if ((Test-Path $log) -and (Select-String -Quiet $log -Pattern 'relaunch:')) { break }; Start-Sleep 1 }
Start-Sleep 25; Picture 3-after
if (Test-Path $log) { Get-Content $log } else { "no $log"; Get-ChildItem "$env:TEMP\plaa*" -Recurse | Select-Object FullName }
$version = Version; $version
$running = Get-Process plaa -ErrorAction Ignore
if ($version -notlike "plaa $New*") { throw "not $New" }
if (-not $running) { throw 'plaa did not open again' }
$running | Stop-Process
"updated to $New and opened again"
