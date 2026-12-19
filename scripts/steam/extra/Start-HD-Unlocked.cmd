@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Runtime\Start-Extra.ps1" -Mode HD -Unlocked
if errorlevel 1 pause
