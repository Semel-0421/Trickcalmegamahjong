Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$created = $false
$mutex = New-Object System.Threading.Mutex($true, 'Local\TrickcalDevTunnelTray', [ref]$created)
if (-not $created) { exit }
$root = Split-Path -Parent $PSScriptRoot
$logDir = Join-Path $root '.superpowers/sdd/12_dev-tunnel/logs'
New-Item -ItemType Directory -Force $logDir | Out-Null
$script:launcher = $null
$script:url = $null
$icon = New-Object System.Windows.Forms.NotifyIcon
$icon.Text = 'Trickcal test server'
$icon.Visible = $true
$menu = New-Object System.Windows.Forms.ContextMenuStrip
$icon.ContextMenuStrip = $menu
$icons = @{}
foreach ($state in @('stopped', 'starting', 'running')) {
    $bitmap = New-Object System.Drawing.Bitmap 16, 16
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $color = switch ($state) { stopped { 'Gray' } starting { 'Orange' } running { 'Green' } }
    $brush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::$color)
    $graphics.FillEllipse($brush, 1, 1, 14, 14)
    $icons[$state] = [System.Drawing.Icon]::FromHandle($bitmap.GetHicon())
    $brush.Dispose(); $graphics.Dispose(); $bitmap.Dispose()
}
function Stop-Tunnel {
    if ($script:launcher) {
        $script:launcher.Refresh()
        if (-not $script:launcher.HasExited) { & taskkill.exe /PID $script:launcher.Id /T /F 2>$null | Out-Null }
        $script:launcher = $null
    }
    $script:url = $null
    $icon.Icon = $icons.stopped
}
function Start-Tunnel {
    if ($script:launcher) { return }
    $script:url = $null
    Remove-Item -Force -ErrorAction SilentlyContinue "$logDir/tunnel.out.log", "$logDir/tunnel.err.log"
    $icon.Icon = $icons.starting
    $script:launcher = Start-Process powershell.exe -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + (Join-Path $PSScriptRoot 'dev-tunnel.ps1') + '"') -WorkingDirectory $root -PassThru -WindowStyle Hidden -RedirectStandardOutput "$logDir/launcher.out.log" -RedirectStandardError "$logDir/launcher.err.log"
}
[void]$menu.Items.Add('Start', $null, [System.EventHandler]{ Start-Tunnel })
[void]$menu.Items.Add('Stop', $null, [System.EventHandler]{ Stop-Tunnel })
[void]$menu.Items.Add('Restart', $null, [System.EventHandler]{ Stop-Tunnel; Start-Tunnel })
[void]$menu.Items.Add('Copy URL', $null, [System.EventHandler]{ if ($script:url) { [System.Windows.Forms.Clipboard]::SetText($script:url) } })
[void]$menu.Items.Add('Open log folder', $null, [System.EventHandler]{ Start-Process explorer.exe -ArgumentList ('"' + $logDir + '"') })
[void]$menu.Items.Add('Quit', $null, [System.EventHandler]{ Stop-Tunnel; [System.Windows.Forms.Application]::Exit() })
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 500
$timer.Add_Tick({
    if ($script:launcher) {
        $script:launcher.Refresh()
        if ($script:launcher.HasExited) { Stop-Tunnel; return }
        if (-not $script:url) {
            $match = Select-String -Path "$logDir/tunnel.*.log" -Pattern 'https://[a-zA-Z0-9-]+\.trycloudflare\.com' -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($match) { $script:url = $match.Matches[0].Value; $icon.Icon = $icons.running }
        }
    }
})
$icon.Icon = $icons.stopped
$timer.Start()
try { [System.Windows.Forms.Application]::Run() }
finally { $timer.Stop(); Stop-Tunnel; $icon.Visible = $false; $icon.Dispose(); $mutex.ReleaseMutex(); $mutex.Dispose() }
