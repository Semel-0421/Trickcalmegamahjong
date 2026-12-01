# Restore the game database from an encrypted R2 backup (Windows PowerShell 5.1 compatible).
#
#   powershell -ExecutionPolicy Bypass -File .\tools\restore-db.ps1            # newest backup
#   powershell -ExecutionPolicy Bypass -File .\tools\restore-db.ps1 -Key trickcal-20261201-092500Z.db.age
#
# Stop the game server first (tray "Stop", or POST /stop to the admin daemon). The script refuses to
# run while port 8787 is listening. The backup is downloaded and decrypted BEFORE anything is
# touched; then the current DB is copied to trickcal.db.before-restore, replaced, and its -wal/-shm
# files are deleted. Reads secrets.env and keys\backup.key from %LOCALAPPDATA%\trickcal-admin.
param(
    [string]$Key = ''
)
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$data = Join-Path $env:LOCALAPPDATA 'trickcal-admin'
$dbDir = Join-Path $data 'data'
$db = Join-Path $dbDir 'trickcal.db'

function Test-ServerListening {
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $iar = $client.BeginConnect('127.0.0.1', 8787, $null, $null)
        if ($iar.AsyncWaitHandle.WaitOne(500) -and $client.Connected) { return $true }
        return $false
    } catch {
        return $false
    } finally {
        $client.Close()
    }
}

if (Test-ServerListening) {
    throw 'The game server is listening on port 8787. Stop the server first, then run this script again.'
}

# The daemon binary does the download + decrypt (it already has the R2 client and age).
$exe = $null
foreach ($profile in 'release', 'debug') {
    $candidate = Join-Path $root "target\$profile\admin-daemon.exe"
    if (Test-Path -LiteralPath $candidate) { $exe = $candidate; break }
}

New-Item -ItemType Directory -Force -Path $dbDir | Out-Null
$restored = Join-Path $dbDir 'trickcal.db.restored'
if (Test-Path -LiteralPath $restored) { Remove-Item -LiteralPath $restored -Force }

$restoreArgs = @('restore', '--out', $restored)
if ($Key -ne '') { $restoreArgs += @('--key', $Key) }

if ($exe) {
    & $exe @restoreArgs
} else {
    Push-Location $root
    try { & cargo run -q -p admin-daemon --release -- @restoreArgs } finally { Pop-Location }
}
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $restored)) {
    throw "Restore failed (exit code $LASTEXITCODE). The current database was not touched."
}

if (Test-Path -LiteralPath $db) {
    $before = "$db.before-restore"
    Copy-Item -LiteralPath $db -Destination $before -Force
    Write-Host "Current database saved as $before"
}
foreach ($suffix in '-wal', '-shm') {
    $side = "$db$suffix"
    if (Test-Path -LiteralPath $side) { Remove-Item -LiteralPath $side -Force }
}
Move-Item -LiteralPath $restored -Destination $db -Force
Write-Host "Restored database written to $db. Start the game server again."
