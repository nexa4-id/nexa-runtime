@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "NEXA_TOKEN="
echo Open http://127.0.0.1:7878/ in your browser. Press Ctrl+C to stop.
if exist nexa.exe (
  nexa.exe registry catalog/dist 7878
) else (
  target\release\nexa.exe registry catalog/dist 7878
)
