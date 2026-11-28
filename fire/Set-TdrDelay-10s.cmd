@echo off
rem VIctory Fire - raise the Windows GPU timeout (TDR) from 2 s to 10 s.
rem Heavy scene loads on full 6 GB cards can take longer than 2 s; Windows then resets the GPU and the game closes.
rem Undo: reg delete "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /f  (and the same for TdrDdiDelay), then restart.
net session >nul 2>&1
if errorlevel 1 ( echo Right-click this file and choose "Run as administrator". & pause & exit /b 1 )
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDelay /t REG_DWORD /d 10 /f
reg add "HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers" /v TdrDdiDelay /t REG_DWORD /d 10 /f
echo.
echo Done. Restart Windows for it to take effect.
pause
