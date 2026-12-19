@echo off
setlocal DisableDelayedExpansion
"%~dp0Favorite-HD.exe" --steam-setup "%~1"
exit /b %errorlevel%
