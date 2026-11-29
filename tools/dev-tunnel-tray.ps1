Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
# Tray client for the admin daemon (tools/admin-daemon). The daemon owns the processes,
# so the tray and the Android app always show the same state.
$created = $false
$mutex = New-Object System.Threading.Mutex($true, 'Local\TrickcalDevTunnelTray', [ref]$created)
if (-not $created) {
    [void][System.Windows.Forms.MessageBox]::Show(
        '트레이 앱이 이미 실행 중입니다. 작업 표시줄 오른쪽 아래 ^(숨은 아이콘)에서 트릭컬 아이콘을 확인하세요.',
        '트릭컬 테스트 서버')
    exit
}
$root = Split-Path -Parent $PSScriptRoot
$api = 'http://127.0.0.1:8790'
$logDir = Join-Path $env:LOCALAPPDATA 'trickcal-admin\logs'
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$script:daemon = $null
$script:status = $null
$script:daemonStartAttempt = $null
$script:statusJob = $null
$script:statusJobStarted = $null
$script:tickCount = 0
$script:exiting = $false
$script:lastErrorTip = $null
$script:lastHealthTip = $null

function Get-CargoExe {
    $cmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $userCargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (Test-Path -LiteralPath $userCargo) { return $userCargo }
    return $null
}
function Get-DaemonExe {
    # Prefer the release binary recorded by tools/install-always-on.ps1 (fast logon start).
    $marker = Join-Path $env:LOCALAPPDATA 'trickcal-admin\daemon-exe'
    if (Test-Path -LiteralPath $marker) {
        $path = (Get-Content -LiteralPath $marker -Raw).Trim()
        if ($path -and (Test-Path -LiteralPath $path)) { return $path }
    }
    $release = Join-Path $root 'target\release\admin-daemon.exe'
    if (Test-Path -LiteralPath $release) { return $release }
    return $null
}
function Write-TrayLog([string]$message) {
    $line = "[{0}] {1}" -f (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), $message
    Add-Content -LiteralPath (Join-Path $logDir 'tray.log') -Value $line -Encoding UTF8
}
function Test-DaemonPort {
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $async = $client.BeginConnect('127.0.0.1', 8790, $null, $null)
        if (-not $async.AsyncWaitHandle.WaitOne(250)) { return $false }
        $client.EndConnect($async)
        return $client.Connected
    } catch {
        return $false
    } finally {
        $client.Close()
    }
}
function Invoke-DaemonAsync([string]$method, [string]$path, [int]$timeoutSec = 2) {
    # Start/restart can wait on port cleanup; keep the HTTP call alive long enough.
    $null = Start-Job -ArgumentList $api, $method, $path, $timeoutSec -ScriptBlock {
        param($base, $method, $path, $timeoutSec)
        try { Invoke-RestMethod -Method $method -Uri "$base$path" -TimeoutSec $timeoutSec } catch { }
    }
}
function Remove-StatusJob {
    if (-not $script:statusJob) { return }
    try {
        if ($script:statusJob.State -eq 'Running') { Stop-Job $script:statusJob -Force -ErrorAction SilentlyContinue }
        Remove-Job $script:statusJob -Force -ErrorAction SilentlyContinue
    } catch { }
    $script:statusJob = $null
    $script:statusJobStarted = $null
}
function Update-TrayIcon {
    if (-not $script:status) {
        $icon.Icon = $icons.offline
        $icon.Text = '트릭컬 테스트 서버: 관리 프로그램 시작 중'
        return
    }
    $stateKey = if ($icons.ContainsKey($script:status.state)) { $script:status.state } else { 'offline' }
    $icon.Icon = $icons[$stateKey]
    $players = if ($script:status.game) { " / 접속 $($script:status.game.connections)명" } else { '' }
    $phone = if ($script:status.phone_remote) { ' / 폰리모콘ON' } else { '' }
    $err = $script:status.last_error
    if ($err -and $script:status.state -eq 'error' -and $err -ne $script:lastErrorTip) {
        $script:lastErrorTip = $err
        $tip = if ($err.Length -gt 180) { $err.Substring(0, 180) + '…' } else { $err }
        Write-TrayLog "error: $err"
        $icon.ShowBalloonTip(8000, '트릭컬 테스트 서버 오류', $tip, 'Error')
    }
    if ($script:status.state -ne 'error') { $script:lastErrorTip = $null }
    $health = $script:status.health
    $problem = $null
    if ($script:status.state -eq 'running' -and $health) {
        if ($health.client -eq $false) { $problem = '클라이언트(5173) 응답 없음' }
        elseif ($health.server -eq $false) { $problem = '게임 서버(8787) 응답 없음' }
    }
    if ($problem) {
        if ($problem -ne $script:lastHealthTip) {
            $script:lastHealthTip = $problem
            Write-TrayLog "unhealthy: $problem"
            $icon.ShowBalloonTip(8000, '트릭컬 테스트 서버 문제', "$problem. 자동으로 다시 시작합니다.", 'Warning')
        }
    } else {
        $script:lastHealthTip = $null
    }
    $text = if ($problem) {
        "트릭컬 문제: $problem"
    } elseif ($err -and $script:status.state -eq 'error') {
        "트릭컬 오류: $err"
    } else {
        "트릭컬 테스트 서버: $($script:status.state)$players$phone"
    }
    $clean = ($text -replace '[\r\n]+', ' ').Trim()
    if (-not $clean) { $clean = '트릭컬 테스트 서버' }
    if ($clean.Length -gt 63) { $clean = $clean.Substring(0, 63) }
    try { $icon.Text = $clean } catch { Write-TrayLog "tooltip: $($_.Exception.Message)" }
}
function Start-DaemonIfNeeded {
    if ($script:exiting) { return }
    if (Test-DaemonPort) { return }
    if ($script:daemon) {
        $script:daemon.Refresh()
        if (-not $script:daemon.HasExited) { return }
        Write-TrayLog ("admin-daemon exited with code " + $script:daemon.ExitCode)
        $script:daemon = $null
    }
    if ($script:daemonStartAttempt -and ((Get-Date) - $script:daemonStartAttempt).TotalSeconds -lt 30) { return }
    $daemonExe = Get-DaemonExe
    try {
        $script:daemonStartAttempt = Get-Date
        if ($daemonExe) {
            Write-TrayLog "starting admin-daemon binary $daemonExe"
            $script:daemon = Start-Process -FilePath $daemonExe -WorkingDirectory $root -PassThru -WindowStyle Hidden
            return
        }
        $cargo = Get-CargoExe
        if (-not $cargo) {
            Write-TrayLog 'cargo not found on PATH; install Rust or add %USERPROFILE%\.cargo\bin'
            $icon.ShowBalloonTip(8000, '트릭컬 테스트 서버', 'cargo를 찾을 수 없습니다. Rust를 설치하거나 PATH에 %USERPROFILE%\.cargo\bin을 추가하세요.', 'Error')
            return
        }
        Write-TrayLog "starting admin-daemon via $cargo"
        $script:daemon = Start-Process -FilePath $cargo -ArgumentList 'run', '-q', '-p', 'admin-daemon' -WorkingDirectory $root -PassThru -WindowStyle Hidden
    } catch {
        Write-TrayLog ("failed to start admin-daemon: " + $_.Exception.Message)
        $icon.ShowBalloonTip(8000, '트릭컬 테스트 서버', '관리 프로그램 시작 실패. 로그 폴더를 확인하세요.', 'Error')
    }
}
function Stop-TrayBackgroundWork {
    foreach ($job in @(Get-Job -ErrorAction SilentlyContinue)) {
        try {
            if ($job.State -eq 'Running') { Stop-Job $job -Force -ErrorAction SilentlyContinue }
            Remove-Job $job -Force -ErrorAction SilentlyContinue
        } catch { }
    }
}
function Stop-DaemonFireAndForget {
    $cargoPid = if ($script:daemon) { $script:daemon.Id } else { 0 }
    $cleanup = @"
try { Invoke-RestMethod -Method POST -Uri '$api/stop' -TimeoutSec 1 } catch {}
if ($cargoPid -gt 0) { & taskkill.exe /PID $cargoPid /T /F 2>`$null | Out-Null }
Get-Process -Name 'admin-daemon' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
"@
    $null = Start-Process -FilePath 'powershell.exe' -ArgumentList @(
        '-NoProfile', '-WindowStyle', 'Hidden', '-Command', $cleanup
    ) -WindowStyle Hidden
}
function Exit-TrayApp {
    if ($script:exiting) { return }
    $script:exiting = $true
    # Tell the always-on watchdog this was the user's choice, not a crash.
    try { Set-Content -LiteralPath (Join-Path $env:LOCALAPPDATA 'trickcal-admin\tray-user-exit') -Value (Get-Date -Format o) } catch { }
    $timer.Stop()
    Remove-StatusJob
    Stop-TrayBackgroundWork
    $icon.Visible = $false
    Stop-DaemonFireAndForget
    try { $icon.Dispose() } catch { }
    try { $mutex.ReleaseMutex(); $mutex.Dispose() } catch { }
    [System.Windows.Forms.Application]::Exit()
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
[void]$menu.Items.Add('서버 켜기', $null, [System.EventHandler]{
    if (-not (Test-DaemonPort)) {
        Start-DaemonIfNeeded
        $icon.ShowBalloonTip(4000, '트릭컬 테스트 서버', '관리 프로그램을 먼저 띄우는 중입니다. 잠시 후 다시 서버 켜기를 눌러 주세요.', 'Info')
        return
    }
    Invoke-DaemonAsync POST '/start' 60
})
[void]$menu.Items.Add('서버 끄기', $null, [System.EventHandler]{ Invoke-DaemonAsync POST '/stop' 15 })
[void]$menu.Items.Add('재시작', $null, [System.EventHandler]{ Invoke-DaemonAsync POST '/restart' 90 })
[void]$menu.Items.Add('접속 링크 복사', $null, [System.EventHandler]{ if ($script:status.url) { [System.Windows.Forms.Clipboard]::SetText($script:status.url) } })
[void]$menu.Items.Add('휴대폰 연결 (QR)', $null, [System.EventHandler]{ Start-Process "$api/pair" })
[void]$menu.Items.Add('로그 폴더 열기', $null, [System.EventHandler]{ Start-Process explorer.exe -ArgumentList ('"' + $logDir + '"') })
[void]$menu.Items.Add('종료 (서버도 끔)', $null, [System.EventHandler]{ Exit-TrayApp })

$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 2000
$timer.Add_Tick({
    if ($script:exiting) { return }
    if ($script:statusJob) {
        $stale = $script:statusJobStarted -and ((Get-Date) - $script:statusJobStarted).TotalSeconds -gt 8
        if ($stale -and $script:statusJob.State -eq 'Running') {
            Remove-StatusJob
        } elseif ($script:statusJob.State -eq 'Completed') {
            $nextStatus = Receive-Job $script:statusJob -ErrorAction SilentlyContinue
            Remove-StatusJob
            if ($nextStatus) { $script:status = $nextStatus }
        } elseif ($script:statusJob.State -eq 'Failed') {
            Remove-StatusJob
        }
    }
    if (-not $script:statusJob) {
        $script:tickCount++
        $script:statusJobStarted = Get-Date
        $script:statusJob = Start-Job -ArgumentList $api -ScriptBlock {
            param($base)
            try { Invoke-RestMethod -Method GET -Uri "$base/status" -TimeoutSec 5 } catch { $null }
        }
        if ($script:tickCount -le 1 -or ($script:tickCount % 15) -eq 0) {
            Start-DaemonIfNeeded
        }
    }
    Update-TrayIcon
})
$icon.Icon = $icons.offline
Start-DaemonIfNeeded
$icon.ShowBalloonTip(3000, '트릭컬 테스트 서버', '트레이에서 실행 중입니다. 아이콘을 우클릭하세요.', 'Info')
$timer.Start()
try { [System.Windows.Forms.Application]::Run() }
finally {
    if (-not $script:exiting) {
        $script:exiting = $true
        Remove-StatusJob
        Stop-TrayBackgroundWork
        try { $icon.Dispose() } catch { }
        try { $mutex.ReleaseMutex(); $mutex.Dispose() } catch { }
    }
}
