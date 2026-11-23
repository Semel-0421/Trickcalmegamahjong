Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
# Tray client for the admin daemon (tools/admin-daemon). The daemon owns the processes,
# so the tray and the Android app always show the same state.
$created = $false
$mutex = New-Object System.Threading.Mutex($true, 'Local\TrickcalDevTunnelTray', [ref]$created)
if (-not $created) { exit }
$root = Split-Path -Parent $PSScriptRoot
$api = 'http://127.0.0.1:8790'
$logDir = Join-Path $env:LOCALAPPDATA 'trickcal-admin\logs'
$script:daemon = $null
$script:status = $null

function Invoke-Daemon([string]$method, [string]$path) {
    try { Invoke-RestMethod -Method $method -Uri "$api$path" -TimeoutSec 3 } catch { $null }
}
function Start-Daemon {
    if (Invoke-Daemon GET '/status') { return }
    $script:daemon = Start-Process cargo -ArgumentList 'run', '-q', '-p', 'admin-daemon' -WorkingDirectory $root -PassThru -WindowStyle Hidden
}

$icon = New-Object System.Windows.Forms.NotifyIcon
$icon.Text = '트릭컬 테스트 서버'
$icon.Visible = $true
$icons = @{}
foreach ($state in @('stopped', 'starting', 'running', 'error', 'offline')) {
    $bitmap = New-Object System.Drawing.Bitmap 16, 16
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $color = switch ($state) { stopped { 'Gray' } starting { 'Orange' } running { 'LimeGreen' } error { 'Red' } offline { 'Black' } }
    $brush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::$color)
    $graphics.FillEllipse($brush, 1, 1, 14, 14)
    $icons[$state] = [System.Drawing.Icon]::FromHandle($bitmap.GetHicon())
    $brush.Dispose(); $graphics.Dispose(); $bitmap.Dispose()
}
$menu = New-Object System.Windows.Forms.ContextMenuStrip
$icon.ContextMenuStrip = $menu
[void]$menu.Items.Add('서버 켜기', $null, [System.EventHandler]{ Invoke-Daemon POST '/start' | Out-Null })
[void]$menu.Items.Add('서버 끄기', $null, [System.EventHandler]{ Invoke-Daemon POST '/stop' | Out-Null })
[void]$menu.Items.Add('재시작', $null, [System.EventHandler]{ Invoke-Daemon POST '/restart' | Out-Null })
[void]$menu.Items.Add('접속 링크 복사', $null, [System.EventHandler]{ if ($script:status.url) { [System.Windows.Forms.Clipboard]::SetText($script:status.url) } })
[void]$menu.Items.Add('휴대폰 연결 (QR)', $null, [System.EventHandler]{ Start-Process "$api/pair" })
[void]$menu.Items.Add('로그 폴더 열기', $null, [System.EventHandler]{ Start-Process explorer.exe -ArgumentList ('"' + $logDir + '"') })
[void]$menu.Items.Add('종료 (서버도 끔)', $null, [System.EventHandler]{ [System.Windows.Forms.Application]::Exit() })

$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 2000
$timer.Add_Tick({
    $script:status = Invoke-Daemon GET '/status'
    if (-not $script:status) { $icon.Icon = $icons.offline; $icon.Text = '트릭컬 테스트 서버: 관리 프로그램 시작 중'; return }
    $icon.Icon = $icons[$script:status.state]
    $players = if ($script:status.game) { " / 접속 $($script:status.game.connections)명" } else { '' }
    $text = "트릭컬 테스트 서버: $($script:status.state)$players"
    $icon.Text = $text.Substring(0, [Math]::Min(63, $text.Length))
})
$icon.Icon = $icons.offline
Start-Daemon
$icon.ShowBalloonTip(3000, '트릭컬 테스트 서버', '트레이에서 실행 중입니다. 아이콘을 우클릭하세요.', 'Info')
$timer.Start()
try { [System.Windows.Forms.Application]::Run() }
finally {
    $timer.Stop()
    Invoke-Daemon POST '/stop' | Out-Null
    if ($script:daemon) { & taskkill.exe /PID $script:daemon.Id /T /F 2>$null | Out-Null }
    $icon.Visible = $false; $icon.Dispose(); $mutex.ReleaseMutex(); $mutex.Dispose()
}
