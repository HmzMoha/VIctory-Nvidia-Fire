@echo off
rem VIctory Fire - the smart launcher: one file for every PC.
rem It looks at your graphics card, processor and RAM, checks Windows for what slows the game down
rem or stops it, looks for a newer Fire, and starts the game with the best settings for this PC.
rem Run it from anywhere: the first time it asks for your game folder and remembers it.
setlocal EnableExtensions
cd /d "%~dp0"
set "HERE=%~dp0"
if "%HERE:~-1%"=="\" set "HERE=%HERE:~0,-1%"
set "SAVED=%HERE%\fire-game-folder.txt"
set "GAME_DIR="
title VIctory Fire

rem 1) This file is in the game folder itself.
if exist "%HERE%\game_scarlett_master.exe" set "GAME_DIR=%HERE%"
rem 2) The folder given last time.
if not defined GAME_DIR if exist "%SAVED%" set /p GAME_DIR=<"%SAVED%"

:ask
if defined GAME_DIR if exist "%GAME_DIR%\game_scarlett_master.exe" goto found
echo.
echo  VIctory Fire: where is your game folder?
echo  Drag the folder that has game_scarlett_master.exe into this window, then press Enter.
echo.
set "GAME_DIR="
set /p "GAME_DIR=Game folder: "
if not defined GAME_DIR goto ask
set "GAME_DIR=%GAME_DIR:"=%"
if "%GAME_DIR:~-1%"=="\" set "GAME_DIR=%GAME_DIR:~0,-1%"
if not exist "%GAME_DIR%\game_scarlett_master.exe" echo  game_scarlett_master.exe is not in "%GAME_DIR%". Try again.
goto ask

:found
>"%SAVED%" echo %GAME_DIR%

rem victory.exe, Fire's own first: beside the fire folder (the Fire release package), then this
rem repository's own build, then the game folder (upstream's release).
set "VICTORY=%HERE%\..\victory.exe"
if not exist "%VICTORY%" set "VICTORY=%HERE%\..\target\release\victory.exe"
if not exist "%VICTORY%" set "VICTORY=%GAME_DIR%\victory.exe"
if not exist "%VICTORY%" (
  echo.
  echo  victory.exe not found. Download the VIctory Fire release from
  echo  https://github.com/HmzMoha/VIctory-Nvidia-Fire/releases ^(victory.exe beside the fire folder^).
  echo.
  pause
  exit /b 1
)

rem What you are about to play: free roam takes frame generation; missions are safer without.
rem (FIRE_MODE=openworld, mission or lowmem set beforehand skips the question.)
if defined FIRE_MODE (
  set "MODE=%FIRE_MODE%"
  goto checks
)
echo.
echo  What are you playing?
echo    1  Open world / free roam  (frame generation on)   ^<- default
echo    2  Mission or heavy scene  (no frame generation, steadier)
echo    3  A scene that keeps crashing  (low memory, lower quality)
choice /c 123 /n /t 8 /d 1 /m "  Press 1, 2 or 3 (8 s, then 1): "
set "MODE=openworld"
if errorlevel 2 set "MODE=mission"
if errorlevel 3 set "MODE=lowmem"

:checks

rem The checks and this PC's settings (fire-check.ps1); 10: a new Fire is installing.
set "SETTINGS=%TEMP%\victory-fire-settings.cmd"
del "%SETTINGS%" >nul 2>&1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%HERE%\fire-check.ps1" -Mode %MODE% -Victory "%VICTORY%" -Here "%HERE%" -Out "%SETTINGS%"
if errorlevel 10 exit /b 0
if not exist "%SETTINGS%" (
  echo  The checks did not run ^(PowerShell^). Starting with safe settings.
  set "FIRE_ARGS=--series-s --dlss performance --fps 30 --set VICTORY_THIN_THREADS=4"
  set "FIRE_KEY=safe"
) else (
  call "%SETTINGS%"
)

rem Settings saved by the F1 menu override launcher options: start clean.
if exist "%LOCALAPPDATA%\victory\victory-settings.txt" move /y "%LOCALAPPDATA%\victory\victory-settings.txt" "%LOCALAPPDATA%\victory\victory-settings.old.txt" >nul 2>&1

rem Shaders: translated once before the game opens (the first start with these settings), so the
rem game does not stop to make them while you play. Done work is kept if you close the window.
set "PRELOAD="
set "MARK=%HERE%\fire-preloaded-%FIRE_KEY%.txt"
if not exist "%MARK%" set "PRELOAD=--preload"
if defined PRELOAD (
  echo.
  echo  First start with these settings: all shaders are translated BEFORE the game opens.
  echo  This can take 5-20 minutes, CPU at full load. It only happens once.
  echo  Closing this window stops it; the next start goes on from where it stopped.
  echo.
)
echo  Game:    "%GAME_DIR%"
echo  Victory: "%VICTORY%"
echo  In game: F3 shows the Fire panel, F1 the settings ^(changes there are kept only until the next Fire start^).
echo.
if defined FIRE_DRYRUN (
  echo DRYRUN WOULD RUN: "%VICTORY%" play "%GAME_DIR%\game_scarlett_master.exe" %FIRE_ARGS% %PRELOAD%
  exit /b 0
)
"%VICTORY%" play "%GAME_DIR%\game_scarlett_master.exe" %FIRE_ARGS% %PRELOAD%
if defined PRELOAD >"%MARK%" echo preloaded
pause
