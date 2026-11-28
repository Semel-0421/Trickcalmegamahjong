# One-shot: keep the play server up after Windows sign-in.
# - Builds a release admin-daemon binary (faster than cargo run on every boot)
# - Writes %LOCALAPPDATA%\trickcal-admin\auto-start so the daemon starts the stack
# - Registers scheduled task TrickcalPlayServer (At logon, current user)
# - Starts the tray now
#
# Run from the repo root on the Windows test PC (not from System32):
#   cd <path\to\Trickcalmegamahjong>
#   powershell -ExecutionPolicy Bypass -File .\tools\install-always-on.ps1
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path -LiteralPath (Join-Path $root 'Cargo.toml'))) {
    throw "Run this script from a checkout of Trickcalmegamahjong (expected Cargo.toml next to tools\). Got root: $root"
}
Set-Location $root
$data = Join-Path $env:LOCALAPPDATA 'trickcal-admin'
New-Item -ItemType Directory -Force -Path $data | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $data 'logs') | Out-Null

$taskName = 'TrickcalPlayServer'
$launchCmd = Join-Path $PSScriptRoot 'always-on-launch.cmd'
if (-not (Test-Path -LiteralPath $launchCmd)) {
    throw "Missing $launchCmd — pull/merge the always-on branch first, then re-run from the repo root."
}

Write-Host '=== Trickcal always-on play server ===' -ForegroundColor Cyan
Write-Host "Repo: $root"
Write-Host "Data: $data"

function Find-Cargo {
    $cmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $userCargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path -LiteralPath $userCargo) { return $userCargo }
    return $null
}

$cargo = Find-Cargo
if (-not $cargo) {
    throw 'cargo not found. Install Rust and re-run.'
}

Write-Host 'Building release admin-daemon (first time may take a few minutes)...'
& $cargo build -q -p admin-daemon --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit $LASTEXITCODE" }

$built = Join-Path $root 'target\release\admin-daemon.exe'
if (-not (Test-Path -LiteralPath $built)) {
    throw "Expected binary missing: $built"
}
$daemonExePath = Join-Path $data 'daemon-exe'
Set-Content -LiteralPath $daemonExePath -Value $built -Encoding UTF8
Write-Host "daemon-exe -> $built"

$autoStart = Join-Path $data 'auto-start'
Set-Content -LiteralPath $autoStart -Value "1`n# Written by tools/install-always-on.ps1`n" -Encoding UTF8
Write-Host "auto-start marker -> $autoStart"

# Prefer an existing live-root; otherwise point at this checkout so auto-deploy can follow main.
$livePath = Join-Path $data 'live-root'
if (-not (Test-Path -LiteralPath $livePath)) {
    Set-Content -LiteralPath $livePath -Value $root -Encoding UTF8
    Write-Host "live-root -> $root (auto-deploy watches origin/main)"
} else {
    Write-Host "live-root: $((Get-Content -LiteralPath $livePath -Raw).Trim())"
}

$existing = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
if ($existing) {
    Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
    Write-Host "Removed previous scheduled task: $taskName"
}

$action = New-ScheduledTaskAction -Execute $launchCmd
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
$settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -StartWhenAvailable `
    -ExecutionTimeLimit ([TimeSpan]::Zero) `
    -RestartCount 3 `
    -RestartInterval (New-TimeSpan -Minutes 1)
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited
Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Settings $settings -Principal $principal | Out-Null
Write-Host "Scheduled task registered: $taskName (At logon for $env:USERNAME)" -ForegroundColor Green

Write-Host 'Starting tray now...'
Start-Process -FilePath (Join-Path $PSScriptRoot 'dev-tunnel-tray.cmd') -WorkingDirectory $root

Write-Host ''
Write-Host 'Done. After the next Windows sign-in the play server starts by itself.' -ForegroundColor Green
Write-Host 'Phone Stop still stops the stack until the next daemon restart; uninstall to disable boot start:'
Write-Host '  powershell -ExecutionPolicy Bypass -File tools/uninstall-always-on.ps1'
Write-Host 'Limits: PC must stay on and signed in; Quick Tunnel URL may change if the tunnel process fully exits.'
