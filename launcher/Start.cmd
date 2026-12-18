@echo off
setlocal
set "check="
if /i "%~1"=="--check" set "check=-CheckOnly"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0Favorite-HD\Start-FVP.ps1" "%~dp0." %check%
if errorlevel 1 (
    pause
    exit /b 1
)
