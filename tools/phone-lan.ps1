$ErrorActionPreference = 'Stop'
# Starts the server and the client for phone tests on the same Wi-Fi (LAN).
# The server stays on 127.0.0.1. Only the Vite client listens on the LAN, and TUNNEL=1 keeps private art out.
# Stop both with Ctrl+C. No firewall rule is added here: see docs/plans/14_smartphone-playtest-setup.ko.md.

$root = Split-Path -Parent $PSScriptRoot
$logDir = Join-Path $root '.superpowers/sdd/14_phone/logs'
New-Item -ItemType Directory -Force $logDir | Out-Null

$ip = Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue |
    Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } |
    Select-Object -First 1
if (-not $ip) {
    Write-Host 'No LAN IPv4 address found. Connect to Wi-Fi first.'
    exit 1
}

$profile = Get-NetConnectionProfile -InterfaceIndex $ip.InterfaceIndex -ErrorAction SilentlyContinue
if ($profile -and $profile.NetworkCategory -ne 'Private') {
    Write-Host "Network '$($profile.Name)' is $($profile.NetworkCategory), not Private. Refusing to start LAN mode."
    Write-Host 'Set it to Private in Windows Settings only on a home network you trust, then run again.'
    exit 1
}

$processes = @()
try {
    $processes += Start-Process cargo -ArgumentList 'run', '-p', 'server' -WorkingDirectory $root -PassThru -WindowStyle Hidden -RedirectStandardOutput "$logDir/server.out.log" -RedirectStandardError "$logDir/server.err.log"
    $env:TUNNEL = '1'
    $processes += Start-Process npm.cmd -ArgumentList 'run', 'dev', '--', '--host', '--strictPort' -WorkingDirectory "$root/client" -PassThru -WindowStyle Hidden -RedirectStandardOutput "$logDir/client.out.log" -RedirectStandardError "$logDir/client.err.log"

    Write-Host ''
    Write-Host "Phone URL (same Wi-Fi only): http://$($ip.IPAddress):5173"
    Write-Host "Logs: $logDir"
    Write-Host 'Press Ctrl+C to stop. Remove any firewall rule you added after the test.'

    while ($true) {
        foreach ($process in $processes) {
            $process.Refresh()
            if ($process.HasExited) { throw "Process $($process.Id) exited; see $logDir" }
        }
        Start-Sleep -Milliseconds 500
    }
} finally {
    foreach ($process in $processes) {
        & taskkill.exe /PID $process.Id /T /F 2>$null | Out-Null
    }
    Remove-Item Env:TUNNEL -ErrorAction SilentlyContinue
    Write-Host 'Stopped server and client.'
}
