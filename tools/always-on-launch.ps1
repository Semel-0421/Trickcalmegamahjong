# Launched at Windows logon (Startup shortcut or TrickcalPlayServer task).
# Starts the tray (which starts admin-daemon; the daemon auto-starts the play stack when
# %LOCALAPPDATA%\trickcal-admin\auto-start exists or TRICKCAL_AUTO_START=1), then stays
# as a watchdog: if the tray dies without the user choosing "종료", it is started again.
$ErrorActionPreference = 'Stop'
$env:TRICKCAL_AUTO_START = '1'

$root = Split-Path -Parent $PSScriptRoot
$data = Join-Path $env:LOCALAPPDATA 'trickcal-admin'
$logDir = Join-Path $data 'logs'
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$log = Join-Path $logDir 'always-on-launch.log'
# Written by the tray when the user picks "종료"; tells the watchdog to stand down.
$userExit = Join-Path $data 'tray-user-exit'

function Write-LaunchLog([string]$message) {
    $line = "[{0}] {1}" -f (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), $message
    Add-Content -LiteralPath $log -Value $line -Encoding UTF8
}

$created = $false
$watchdogMutex = New-Object System.Threading.Mutex($true, 'Local\TrickcalTrayWatchdog', [ref]$created)
if (-not $created) { exit }

Write-LaunchLog "logon launch (root=$root)"
$trayCmd = Join-Path $PSScriptRoot 'dev-tunnel-tray.cmd'
if (-not (Test-Path -LiteralPath $trayCmd)) {
    Write-LaunchLog "missing tray launcher: $trayCmd"
    exit 1
}
Remove-Item -LiteralPath $userExit -ErrorAction SilentlyContinue

function Test-TrayRunning {
    $m = $null
    if ([System.Threading.Mutex]::TryOpenExisting('Local\TrickcalDevTunnelTray', [ref]$m)) {
        $m.Dispose(); return $true
    }
    return $false
}

$restarts = @()
while ($true) {
    if (Test-Path -LiteralPath $userExit) {
        Write-LaunchLog 'tray closed by user; watchdog stops'
        break
    }
    if (-not (Test-TrayRunning)) {
        # Back off if the tray keeps dying (5 starts in 10 minutes).
        $now = Get-Date
        $restarts = @($restarts | Where-Object { ($now - $_).TotalMinutes -lt 10 })
        if ($restarts.Count -ge 5) {
            Write-LaunchLog 'tray crashed 5 times in 10 minutes; waiting 10 minutes'
            Start-Sleep -Seconds 600
            $restarts = @()
            continue
        }
        $restarts += $now
        Start-Process -FilePath $trayCmd -WorkingDirectory $root
        Write-LaunchLog 'tray start requested'
        Start-Sleep -Seconds 20
        continue
    }
    Start-Sleep -Seconds 30
}
