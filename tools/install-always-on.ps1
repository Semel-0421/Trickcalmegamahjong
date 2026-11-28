# One-shot: keep the play server up after Windows sign-in.
# - Builds a release admin-daemon binary (faster than cargo run on every boot)
# - Writes %LOCALAPPDATA%\trickcal-admin\auto-start so the daemon starts the stack
# - Registers logon start: scheduled task TrickcalPlayServer, or a per-user Startup shortcut if task registration is denied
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

# A running admin-daemon.exe locks target\release and cargo fails with os error 5.
Write-Host 'Stopping a running tray or admin-daemon so the release binary can be replaced...'
try { Invoke-RestMethod -Method POST -Uri 'http://127.0.0.1:8790/stop' -TimeoutSec 3 | Out-Null } catch {}
Get-CimInstance Win32_Process -ErrorAction SilentlyContinue |
    Where-Object {
        $_.ProcessId -ne $PID -and (
            ($_.CommandLine -and ($_.CommandLine -like '*dev-tunnel-tray.ps1*' -or $_.CommandLine -like '*always-on-launch.ps1*')) -or
            $_.Name -eq 'admin-daemon.exe'
        )
    } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
Get-Process -Name 'admin-daemon' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1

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

function Install-LogonShortcut {
    $startup = [Environment]::GetFolderPath('Startup')
    New-Item -ItemType Directory -Force -Path $startup | Out-Null
    $lnk = Join-Path $startup 'TrickcalPlayServer.lnk'
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($lnk)
    $shortcut.TargetPath = $launchCmd
    $shortcut.WorkingDirectory = $root
    $shortcut.WindowStyle = 7
    $shortcut.Description = 'Trickcal play server'
    $shortcut.Save()
    Write-Host "Logon shortcut: $lnk" -ForegroundColor Green
}

try {
    $existing = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
    if ($existing) {
        Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
        Write-Host "Removed previous scheduled task: $taskName"
    }
    # No principal and no restart policy: those settings return access denied without an elevated token.
    $action = New-ScheduledTaskAction -Execute $launchCmd
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
    Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Force | Out-Null
    Write-Host "Scheduled task registered: $taskName (At logon for $env:USERNAME)" -ForegroundColor Green
} catch {
    Write-Host "Scheduled task skipped: $($_.Exception.Message)"
    Write-Host 'Using the current user Startup folder instead (no administrator prompt).'
    Install-LogonShortcut
}

Write-Host 'Starting tray now...'
Start-Process -FilePath (Join-Path $PSScriptRoot 'dev-tunnel-tray.cmd') -WorkingDirectory $root

Write-Host ''
Write-Host 'Done. After the next Windows sign-in the play server starts by itself.' -ForegroundColor Green
Write-Host 'Phone Stop still stops the stack until the next daemon restart; uninstall to disable boot start:'
Write-Host '  powershell -ExecutionPolicy Bypass -File tools/uninstall-always-on.ps1'
Write-Host 'Limits: PC must stay on and signed in; Quick Tunnel URL may change if the tunnel process fully exits.'
