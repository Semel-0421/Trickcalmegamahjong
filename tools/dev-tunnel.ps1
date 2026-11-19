$ErrorActionPreference = 'Stop'
$cloudflared = Get-Command cloudflared -ErrorAction SilentlyContinue
if (-not $cloudflared) {
    Write-Host 'Install cloudflared: winget install --id Cloudflare.cloudflared'
    exit 1
}
$root = Split-Path -Parent $PSScriptRoot
$logDir = Join-Path $root '.superpowers/sdd/12_dev-tunnel/logs'
New-Item -ItemType Directory -Force $logDir | Out-Null
$processes = @()
try {
    $processes += Start-Process cargo -ArgumentList 'run', '-p', 'server' -WorkingDirectory $root -PassThru -WindowStyle Hidden -RedirectStandardOutput "$logDir/server.out.log" -RedirectStandardError "$logDir/server.err.log"
    $env:TUNNEL = '1'
    $processes += Start-Process npm.cmd -ArgumentList 'run', 'dev', '--', '--strictPort' -WorkingDirectory "$root/client" -PassThru -WindowStyle Hidden -RedirectStandardOutput "$logDir/client.out.log" -RedirectStandardError "$logDir/client.err.log"
    $processes += Start-Process $cloudflared.Source -ArgumentList 'tunnel', '--url', 'http://localhost:5173' -WorkingDirectory $root -PassThru -WindowStyle Hidden -RedirectStandardOutput "$logDir/tunnel.out.log" -RedirectStandardError "$logDir/tunnel.err.log"
    $url = $null
    while ($true) {
        foreach ($process in $processes) {
            $process.Refresh()
            if ($process.HasExited) { throw "Process $($process.Id) exited; see $logDir" }
        }
        if (-not $url) {
            $match = Select-String -Path "$logDir/tunnel.*.log" -Pattern 'https://[a-zA-Z0-9-]+\.trycloudflare\.com' -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($match) { $url = $match.Matches[0].Value; Write-Host $url }
        }
        Start-Sleep -Milliseconds 500
    }
} finally {
    foreach ($process in $processes) {
        & taskkill.exe /PID $process.Id /T /F 2>$null | Out-Null
    }
}
