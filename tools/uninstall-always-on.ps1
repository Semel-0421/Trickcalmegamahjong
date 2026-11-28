# Remove Windows logon auto-start for the play server.
# Does not stop a running tray/daemon; use the tray Quit menu for that.
$ErrorActionPreference = 'Stop'

$taskName = 'TrickcalPlayServer'
$data = Join-Path $env:LOCALAPPDATA 'trickcal-admin'

$existing = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
if ($existing) {
    Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
    Write-Host "Removed scheduled task: $taskName" -ForegroundColor Green
} else {
    Write-Host "No scheduled task named $taskName"
}

$startupLnk = Join-Path ([Environment]::GetFolderPath('Startup')) 'TrickcalPlayServer.lnk'
if (Test-Path -LiteralPath $startupLnk) {
    Remove-Item -LiteralPath $startupLnk -Force
    Write-Host "Removed logon shortcut: $startupLnk" -ForegroundColor Green
} else {
    Write-Host 'No Startup shortcut'
}

$autoStart = Join-Path $data 'auto-start'
if (Test-Path -LiteralPath $autoStart) {
    Remove-Item -LiteralPath $autoStart -Force
    Write-Host "Removed auto-start marker: $autoStart"
} else {
    Write-Host 'No auto-start marker'
}

Write-Host 'Boot auto-start disabled. Running processes were left alone.'
