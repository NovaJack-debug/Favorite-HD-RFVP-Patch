@echo off
setlocal
set "FVP_SCRIPT_ROOT=%~dp0"
if "%~1"=="" goto select
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Start-FVP.ps1" "%~1"
goto done
:select
powershell.exe -NoProfile -STA -ExecutionPolicy Bypass -Command "Add-Type -AssemblyName System.Windows.Forms; $p=New-Object Windows.Forms.FolderBrowserDialog; if($p.ShowDialog() -eq 'OK'){ & (Join-Path $env:FVP_SCRIPT_ROOT 'Start-FVP.ps1') $p.SelectedPath }"
:done
if errorlevel 1 pause
