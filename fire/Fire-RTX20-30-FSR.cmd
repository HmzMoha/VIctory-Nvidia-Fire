@echo off
rem VIctory Fire - RTX 20/30 (no DLSS frame generation): Series S, DLSS Performance, AMD FSR 3 frame generation 2x (needs AMD FidelityFX DLLs: victory.exe get-fsr), 4 list threads for 6-core CPUs.
rem Put this file beside victory.exe and game_scarlett_master.exe in YOUR OWN dump folder.
cd /d "%~dp0"
if not exist "victory.exe" ( echo victory.exe not found. Put this file beside victory.exe. & pause & exit /b 1 )
if not exist "game_scarlett_master.exe" ( echo game_scarlett_master.exe not found beside this file. & pause & exit /b 1 )
rem Settings saved by the F1 menu override launcher options: start clean.
if exist "%LOCALAPPDATA%\victory\victory-settings.txt" ren "%LOCALAPPDATA%\victory\victory-settings.txt" victory-settings.old.txt 2>nul
victory.exe play --series-s --dlss performance --framegen 2 --fg-type fsr --set VICTORY_THIN_THREADS=4
pause
