# Wrapper around tools/build_player_apk.py for Windows PowerShell operators.
# Examples:
#   powershell -ExecutionPolicy Bypass -File .\tools\build-player-apk.ps1
#   powershell -ExecutionPolicy Bypass -File .\tools\build-player-apk.ps1 -GameUrl https://usermic-5aoinhp.tail53203b.ts.net/
param(
    [string]$GameUrl = "",
    [string]$AdminDir = "",
    [string]$DownloadDir = "",
    [string]$ReleaseCopy = ""
)
$ErrorActionPreference = 'Stop'
$scriptPath = Join-Path $PSScriptRoot 'build_player_apk.py'
$pyArgs = @($scriptPath)
if ($GameUrl) { $pyArgs += @('--game-url', $GameUrl) }
if ($AdminDir) { $pyArgs += @('--admin-dir', $AdminDir) }
if ($DownloadDir) { $pyArgs += @('--download-dir', $DownloadDir) }
if ($ReleaseCopy) { $pyArgs += @('--release-copy', $ReleaseCopy) }

if (Get-Command py -ErrorAction SilentlyContinue) {
    & py -3 @pyArgs
} else {
    & python @pyArgs
}
exit $LASTEXITCODE
