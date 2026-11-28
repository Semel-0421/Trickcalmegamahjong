@echo off
REM Windows logon entry for the always-on play server (see install-always-on.ps1).
start "" powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "%~dp0always-on-launch.ps1"
