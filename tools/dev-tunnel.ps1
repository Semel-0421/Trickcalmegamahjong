$ErrorActionPreference = 'Stop'
$python = Get-Command python -ErrorAction SilentlyContinue
if (-not $python) {
    Write-Host 'Python 3 is required for the auto-deploy launcher.'
    exit 1
}
& $python.Source (Join-Path $PSScriptRoot 'auto_deploy.py')
exit $LASTEXITCODE
