# One-shot setup: game server runs on this PC; phone is the Tailscale remote control.
# Run from the repo root (or double-click after git pull).
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$data = Join-Path $env:LOCALAPPDATA 'trickcal-admin'
New-Item -ItemType Directory -Force -Path $data | Out-Null

function Find-Tailscale {
    $cmd = Get-Command tailscale -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $fixed = 'C:\Program Files\Tailscale\tailscale.exe'
    if (Test-Path -LiteralPath $fixed) { return $fixed }
    return $null
}

Write-Host '=== 트릭컬: 로컬 PC 서버 + 휴대폰 리모콘 설정 ===' -ForegroundColor Cyan

$ts = Find-Tailscale
if (-not $ts) {
    [void][System.Windows.Forms.MessageBox]::Show(
        "Tailscale이 없습니다.`nhttps://tailscale.com/download 에서 PC용을 설치한 뒤 다시 실행하세요.",
        '휴대폰 리모콘 설정')
    Start-Process 'https://tailscale.com/download'
    exit 1
}

$ip = & $ts ip -4 2>$null | Select-Object -First 1
if (-not $ip) {
    [void][System.Windows.Forms.MessageBox]::Show(
        "Tailscale에 로그인되어 있지 않습니다.`nPC Tailscale 앱에서 로그인한 뒤 이 스크립트를 다시 실행하세요.",
        '휴대폰 리모콘 설정')
    exit 1
}
Write-Host "Tailscale OK: $ip"

$livePath = Join-Path $data 'live-root'
if (-not (Test-Path -LiteralPath $livePath)) {
    $defaultLive = Join-Path (Split-Path $root -Parent) 'Trickcalmegamahjong-live'
    $answer = [System.Windows.Forms.MessageBox]::Show(
        "자동 배포용 라이브 폴더를 만들까요?`n$defaultLive`n`n예 = 생성, 아니오 = 현재 폴더만 사용",
        '휴대폰 리모콘 설정', 'YesNo')
    if ($answer -eq 'Yes') {
        if (-not (Test-Path -LiteralPath $defaultLive)) {
            git worktree add --detach $defaultLive origin/main
        }
        $utf8 = New-Object System.Text.UTF8Encoding $false
        [System.IO.File]::WriteAllText($livePath, "$defaultLive`n", $utf8)
        Write-Host "live-root -> $defaultLive"
    } else {
        Write-Host 'live-root 생략 (현재 체크아웃에서 서버 실행)'
    }
} else {
    Write-Host "live-root: $(Get-Content -LiteralPath $livePath -Raw)".Trim()
}

$apkHint = Join-Path $root 'admin-app\app\build\outputs\apk\debug\app-debug.apk'
$msg = @"
다음 순서:

1) 휴대폰에도 Tailscale 설치 후 같은 계정으로 로그인
2) 관리자 APK 설치 (없으면 PC에서):
   cd admin-app
   .\gradlew.bat assembleDebug
   결과: $apkHint
3) 확인을 누르면 트레이가 실행됩니다
4) 트레이 → 휴대폰 연결 (QR) → 앱 설정에서 QR 스캔
5) 휴대폰에서 켜기/끄기/재시작 = PC 서버 리모콘

PC Tailscale IP: $ip
"@
[void][System.Windows.Forms.MessageBox]::Show($msg, '휴대폰 리모콘 설정')

$tray = Join-Path $PSScriptRoot 'dev-tunnel-tray.cmd'
if (Test-Path -LiteralPath $tray) {
    Start-Process -FilePath $tray
    Write-Host '트레이 시작됨. 숨은 아이콘에서 트릭컬을 찾으세요.'
} else {
    Write-Host "트레이를 찾을 수 없습니다: $tray"
}

Write-Host ''
Write-Host '로그인할 때마다 플레이 서버를 자동으로 켜려면:'
Write-Host '  powershell -ExecutionPolicy Bypass -File tools/install-always-on.ps1'
