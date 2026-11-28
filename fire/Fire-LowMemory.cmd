@echo off
rem VIctory Fire - lowest memory: no DLSS, no frame gen, no reflections/water light, smaller texture budget (needs a Fire build for the texture caps)
rem Put this file beside victory.exe and game_scarlett_master.exe in YOUR OWN dump folder.
cd /d "%~dp0"
if not exist "victory.exe" ( echo victory.exe not found. Put this file beside victory.exe. & pause & exit /b 1 )
if not exist "game_scarlett_master.exe" ( echo game_scarlett_master.exe not found beside this file. & pause & exit /b 1 )
rem Settings saved by the F1 menu override launcher options: start clean.
if exist "%LOCALAPPDATA%\victory\victory-settings.txt" ren "%LOCALAPPDATA%\victory\victory-settings.txt" victory-settings.old.txt 2>nul
victory.exe play --series-s --dlss off --set VICTORY_THIN_THREADS=4 --set VICTORY_TEXTURE_ROOM_PERCENT=50 --set VICTORY_TEXTURE_MAX_DIM=512 --set VICTORY_TEXTURE_MAX_DIM_AUX=256 --set VICTORY_TEXTURE_PRESSURE_CAP=75 --set VICTORY_AMBIENT_SPECULAR= --set VICTORY_WATER_LIGHT=0
pause
