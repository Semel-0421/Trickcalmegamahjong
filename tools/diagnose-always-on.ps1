# Read-only: print why the tray is not green and whether the phone remocon can reach :8790.
# From the repo root on the Windows test PC:
#   powershell -ExecutionPolicy Bypass -File .\tools\diagnose-always-on.ps1
$ErrorActionPreference = 'Continue'

Write-Host '=== Trickcal always-on diagnose ===' -ForegroundColor Cyan

$logDir = Join-Path $env:LOCALAPPDATA 'trickcal-admin\logs'
$dataDir = Join-Path $env:LOCALAPPDATA 'trickcal-admin'

Write-Host ''
Write-Host '--- /status (tray color comes from state) ---' -ForegroundColor Yellow
$status = $null
try {
    $status = Invoke-RestMethod -Method GET -Uri 'http://127.0.0.1:8790/status' -TimeoutSec 3
} catch {
    Write-Host "daemon not reachable on 127.0.0.1:8790 — $($_.Exception.Message)" -ForegroundColor Red
}
if ($status) {
    Write-Host ("state        = {0}" -f $status.state)
    Write-Host ("url          = {0}" -f $status.url)
    Write-Host ("phone_remote = {0}" -f $status.phone_remote)
    Write-Host ("last_error   = {0}" -f $status.last_error)
    Write-Host ("keep_alive   = {0}" -f $status.keep_alive)
    $procs = $status.processes
    if ($procs) {
        $procs | ForEach-Object {
            Write-Host ("proc {0} alive={1}" -f $_.name, $_.alive)
        }
    }
    switch ($status.state) {
        'running' { Write-Host 'Tray should be GREEN. Play = Copy URL (not :8790).' -ForegroundColor Green }
        'starting' { Write-Host 'Tray ORANGE: waiting for tunnel URL and game server :8787.' -ForegroundColor DarkYellow }
        'error' { Write-Host 'Tray RED: see last_error and logs below.' -ForegroundColor Red }
        'stopped' { Write-Host 'Tray GRAY: right-click → 서버 켜기.' -ForegroundColor Gray }
        default { Write-Host "Unexpected state: $($status.state)" }
    }
}

Write-Host ''
Write-Host '--- markers ---' -ForegroundColor Yellow
foreach ($name in @('live-root', 'daemon-exe', 'auto-start')) {
    $p = Join-Path $dataDir $name
    if (Test-Path -LiteralPath $p) {
        $raw = [System.IO.File]::ReadAllBytes($p)
        $bom = ($raw.Length -ge 3 -and $raw[0] -eq 0xEF -and $raw[1] -eq 0xBB -and $raw[2] -eq 0xBF)
        $text = [System.IO.File]::ReadAllText($p).Trim().Trim([char]0xFEFF)
        Write-Host ("{0}: bom={1} text={2}" -f $name, $bom, $text)
    } else {
        Write-Host ("{0}: (missing)" -f $name)
    }
}

Write-Host ''
Write-Host '--- listeners ---' -ForegroundColor Yellow
netstat -ano | Select-String -Pattern ':8790|:5173|:8787' | ForEach-Object { $_.Line }

Write-Host ''
Write-Host '--- Tailscale ---' -ForegroundColor Yellow
$ts = 'C:\Program Files\Tailscale\tailscale.exe'
if (Test-Path -LiteralPath $ts) {
    & $ts ip -4 2>&1
    & $ts status 2>&1 | Select-Object -First 20
    & $ts funnel status 2>&1
} else {
    Write-Host 'tailscale.exe not found'
}

Write-Host ''
Write-Host '--- recent logs ---' -ForegroundColor Yellow
if (Test-Path -LiteralPath $logDir) {
    Get-ChildItem -LiteralPath $logDir -File | Sort-Object LastWriteTime -Descending |
        Select-Object -First 12 |
        ForEach-Object { Write-Host ("{0}  {1} bytes  {2}" -f $_.Name, $_.Length, $_.LastWriteTime) }
    foreach ($name in @('tray.log', 'server.log', 'client.log', 'tunnel.log')) {
        $p = Join-Path $logDir $name
        if (Test-Path -LiteralPath $p) {
            Write-Host ""
            Write-Host "==== $name (tail) ====" -ForegroundColor DarkCyan
            Get-Content -LiteralPath $p -Tail 25
        }
    }
    Start-Process explorer.exe -ArgumentList ('"' + $logDir + '"')
} else {
    Write-Host "no log dir at $logDir"
}

Write-Host ''
Write-Host 'Reminder:' -ForegroundColor Cyan
Write-Host '  Play URL  = tray "접속 링크 복사" (https://....ts.net or trycloudflare) — open in phone browser'
Write-Host '  Admin :8790 = Android remocon only — phone must run Tailscale, same account as PC'
Write-Host '  Wi-Fi alone cannot reach 100.x:8790 by design.'
