# Starts plaa from its portable zip in Windows' background session, which has no desktop: it must end by itself, without a crash.
param([Parameter(Mandatory)] [string] $Zip)
$ErrorActionPreference = 'Stop'
$folder = Join-Path $env:SystemDrive "plaa-no-desktop-$PID"
Expand-Archive $Zip $folder
$action = New-ScheduledTaskAction -Execute "$folder\plaa.exe"
Register-ScheduledTask -TaskName plaa-no-desktop -Action $action -User SYSTEM | Out-Null
try {
    Start-ScheduledTask plaa-no-desktop
    $running = 0x41301, 0x41303
    for ($wait = 0; $wait -lt 60; $wait++) {
        Start-Sleep 1
        $result = (Get-ScheduledTaskInfo plaa-no-desktop).LastTaskResult
        if ($result -notin $running) { break }
    }
    Stop-ScheduledTask plaa-no-desktop
} finally {
    Unregister-ScheduledTask plaa-no-desktop -Confirm:$false
}
if ($result -ne 0) { throw ('FAIL: plaa ended with 0x{0:X8} without a desktop' -f $result) }
Write-Host 'Passed: plaa ended by itself with 0'
