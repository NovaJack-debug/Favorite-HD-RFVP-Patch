@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Runtime\Start-Extra.ps1" -ImportSD -Source "%~1"
pause
