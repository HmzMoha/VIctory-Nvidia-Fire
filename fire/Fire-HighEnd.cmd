@echo off
rem VIctory Fire - strong PCs: RTX 40/50 with 10+ GB, 8+ core CPU, 32 GB RAM. Series X 2560x1440, DLSS Quality, DLSS frame generation 2x (RTX 50: try --framegen 3 or 4). Default 8 list threads.
rem Put this file beside victory.exe and game_scarlett_master.exe in YOUR OWN dump folder.
cd /d "%~dp0"
if not exist "victory.exe" ( echo victory.exe not found. Put this file beside victory.exe. & pause & exit /b 1 )
if not exist "game_scarlett_master.exe" ( echo game_scarlett_master.exe not found beside this file. & pause & exit /b 1 )
rem Settings saved by the F1 menu override launcher options: start clean.
if exist "%LOCALAPPDATA%\victory\victory-settings.txt" ren "%LOCALAPPDATA%\victory\victory-settings.txt" victory-settings.old.txt 2>nul
victory.exe play --dlss quality --framegen 2 --fg-type dlss
pause
