# Launched by the TrickcalPlayServer scheduled task at Windows logon.
# Starts the tray (which starts admin-daemon); the daemon auto-starts the play stack
# when %LOCALAPPDATA%\trickcal-admin\auto-start exists or TRICKCAL_AUTO_START=1.
$ErrorActionPreference = 'Stop'
$env:TRICKCAL_AUTO_START = '1'

$root = Split-Path -Parent $PSScriptRoot
$logDir = Join-Path $env:LOCALAPPDATA 'trickcal-admin\logs'
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$log = Join-Path $logDir 'always-on-launch.log'

function Write-LaunchLog([string]$message) {
    $line = "[{0}] {1}" -f (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), $message
    Add-Content -LiteralPath $log -Value $line -Encoding UTF8
}

Write-LaunchLog "logon launch (root=$root)"

$trayCmd = Join-Path $PSScriptRoot 'dev-tunnel-tray.cmd'
if (-not (Test-Path -LiteralPath $trayCmd)) {
    Write-LaunchLog "missing tray launcher: $trayCmd"
    exit 1
}

# Mutex inside the tray script prevents a second instance; Start-Process is fine every logon.
Start-Process -FilePath $trayCmd -WorkingDirectory $root
Write-LaunchLog 'tray start requested'
