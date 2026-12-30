param([string] $Label, [string] $Out, [string] $Msi = '')
$ErrorActionPreference = 'Continue'
$log = Join-Path $Out "$Label.txt"
function Say($text) { $text | Out-String -Width 300 | Add-Content $log }
Say "$Label as $(whoami), session $((Get-Process -Id $PID).SessionId), interactive $([Environment]::UserInteractive)"
if ($Msi) {
    $run = Start-Process msiexec.exe -ArgumentList '/i', "`"$Msi`"", '/qn', '/norestart' -PassThru -Wait
    Say "msiexec ended with $($run.ExitCode)"
}
$exe = Join-Path $env:LOCALAPPDATA 'Programs\plaa\plaa.exe'
Say "$exe exists: $(Test-Path $exe)"
$env:RUST_BACKTRACE = '1'
foreach ($arguments in @('--version', '')) {
    $name = if ($arguments) { 'version' } else { 'bare' }
    $options = @{ FilePath = $exe; PassThru = $true; RedirectStandardOutput = "$Out\$Label-$name-out.txt"; RedirectStandardError = "$Out\$Label-$name-err.txt" }
    if ($arguments) { $options.ArgumentList = $arguments }
    $started = Get-Date
    $process = Start-Process @options
    $null = $process.Handle
    if ($process.WaitForExit(20000)) {
        Say ("plaa '{0}' ended after {1:N1}s with {2} (0x{2:X8})" -f $arguments, ((Get-Date) - $started).TotalSeconds, $process.ExitCode)
    } else {
        $process.Refresh()
        Say "plaa '$arguments' still runs after 20s, window '$($process.MainWindowTitle)' $($process.MainWindowHandle)"
        Stop-Process -Id $process.Id -Force
    }
    Start-Sleep 1
    Say (Get-Content "$Out\$Label-$name-out.txt" -ErrorAction SilentlyContinue)
    Say (Get-Content "$Out\$Label-$name-err.txt" -TotalCount 60 -ErrorAction SilentlyContinue)
}
Say 'finished'
