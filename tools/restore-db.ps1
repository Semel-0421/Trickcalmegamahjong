<#
.SYNOPSIS
  Restores the login database from an encrypted R2 backup.

.DESCRIPTION
  1. Stops the play stack through the local admin daemon (POST 127.0.0.1:8790/stop).
  2. Moves the current DB file (and -wal / -shm) aside as <name>.bak-<timestamp>.
  3. Calls `admin-daemon restore-db` to download, decrypt and write the chosen backup.

  Needs R2 keys in %LOCALAPPDATA%\trickcal-admin\secrets.env and the original
  keys\backup.key. Start the play stack again afterwards (phone app or tray).

.PARAMETER File
  Backup object name (trickcal-yyyyMMdd-HHmmss.db.age). Default: newest.

.PARAMETER To
  Restore into another file instead of replacing the live DB (then nothing is stopped
  or moved aside).

.PARAMETER Exe
  Path to admin-daemon.exe. Default: the release or debug build under the repo's target
  folder (or CARGO_TARGET_DIR), else `cargo run -p admin-daemon --`.
#>
param(
  [string]$File,
  [string]$To,
  [string]$Exe
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$adminDir = Join-Path $env:LOCALAPPDATA 'trickcal-admin'
$liveDb = Join-Path $adminDir 'data\trickcal.db'

$cliArgs = @('restore-db')
if ($File) { $cliArgs += @('--file', $File) }
if ($To) { $cliArgs += @('--to', $To) }

function Invoke-Restore {
  if ($Exe) { & $Exe @cliArgs; return }
  $targets = @($env:CARGO_TARGET_DIR, (Join-Path $repo 'target')) | Where-Object { $_ }
  foreach ($t in $targets) {
    foreach ($profile in 'release', 'debug') {
      $candidate = Join-Path $t "$profile\admin-daemon.exe"
      if (Test-Path $candidate) { & $candidate @cliArgs; return }
    }
  }
  Push-Location $repo
  try { & cargo run -q -p admin-daemon -- @cliArgs } finally { Pop-Location }
}

if ($To) {
  Invoke-Restore
  if ($LASTEXITCODE -ne 0) { throw "restore-db failed (exit $LASTEXITCODE)" }
  return
}

# 1. Stop the server so nothing writes to the DB. The daemon takes a last backup on stop.
try {
  Invoke-RestMethod -Method Post -Uri 'http://127.0.0.1:8790/stop' -TimeoutSec 60 | Out-Null
  Write-Host 'Play stack stopped.'
} catch {
  Write-Warning 'Admin daemon not reachable; assuming the server is already stopped.'
}
Start-Sleep -Seconds 2

# 2. Keep the current DB.
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
foreach ($suffix in '', '-wal', '-shm') {
  $path = "$liveDb$suffix"
  if (Test-Path $path) {
    Move-Item -LiteralPath $path -Destination "$path.bak-$stamp"
  }
}
if (Test-Path "$liveDb.bak-$stamp") { Write-Host "Old DB kept as $liveDb.bak-$stamp" }

# 3. Download, decrypt, write.
Invoke-Restore
if ($LASTEXITCODE -ne 0) {
  # Put the old DB back so a failed restore leaves things as they were.
  foreach ($suffix in '', '-wal', '-shm') {
    $bak = "$liveDb$suffix.bak-$stamp"
    if (Test-Path $bak) { Move-Item -LiteralPath $bak -Destination "$liveDb$suffix" }
  }
  throw "restore-db failed (exit $LASTEXITCODE); previous DB put back."
}
Write-Host 'Done. Start the play stack again to use the restored data.'
