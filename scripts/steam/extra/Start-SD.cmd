@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Runtime\Start-Extra.ps1" -Mode SD
if errorlevel 1 pause
