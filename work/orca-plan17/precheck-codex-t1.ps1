# Exit 0 only on 2026-11-26 before Task 1 start marker exists.
$ErrorActionPreference = "Stop"
$today = (Get-Date).ToString("yyyy-MM-dd")
$marker = Join-Path $PSScriptRoot ".codex-t1-started"
if ($today -ne "2026-11-26") { exit 1 }
if (Test-Path -LiteralPath $marker) { exit 1 }
exit 0
