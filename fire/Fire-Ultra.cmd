@echo off
rem VIctory Fire - ULTRA (experimental): RTX 50 / 4090 with 16+ GB VRAM, 8+ core CPU, 32+ GB RAM. Series X 1440p, DLSS Quality, DLSS frame generation 4x, rendering capped at 30 (the title's own rate) for even frame pacing = 120 shown, more of the card's memory for textures and buffer copies (less waiting and less traffic over the bus). RTX 40: change --framegen 4 to 2.
rem Run it from anywhere: the first time it asks for your game folder and remembers it.
setlocal EnableExtensions
cd /d "%~dp0"
set "HERE=%~dp0"
if "%HERE:~-1%"=="\" set "HERE=%HERE:~0,-1%"
set "SAVED=%HERE%\fire-game-folder.txt"
set "GAME_DIR="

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
  echo  https://github.com/HmzMoha/VIctory-Nvidia-Fire/releases ^(victory.exe beside the fire folder^),
  echo  or put upstream's victory.exe from
  echo  https://github.com/trustno1-coder/VIctory-NVIDIA/releases and put it in
  echo  "%GAME_DIR%", or build this repository: cargo build --release --locked -p victory
  echo.
  pause
  exit /b 1
)

rem Settings saved by the F1 menu override launcher options: start clean.
if exist "%LOCALAPPDATA%\victory\victory-settings.txt" move /y "%LOCALAPPDATA%\victory\victory-settings.txt" "%LOCALAPPDATA%\victory\victory-settings.old.txt" >nul 2>&1

rem Shaders: translated once before the game opens (the first start of each launcher), so the
rem game does not stop to make them while you play. Delete fire-preloaded-*.txt after a new
rem victory.exe or GPU driver to do it again. Done work is kept if you close the window.
set "PRELOAD="
set "MARK=%HERE%\fire-preloaded-%~n0.txt"
if not exist "%MARK%" set "PRELOAD=--preload"
if defined PRELOAD (
  echo.
  echo  First start of this launcher: all shaders are translated BEFORE the game opens.
  echo  This can take 5-20 minutes, CPU at full load. It only happens once.
  echo  Closing this window stops it; the next start goes on from where it stopped.
  echo.
)
echo  Game:    "%GAME_DIR%"
echo  Victory: "%VICTORY%"
"%VICTORY%" play "%GAME_DIR%\game_scarlett_master.exe" --series-s --dlss quality --framegen 4 --fg-type dlss --fps 30 --set VICTORY_TEXTURE_ROOM_PERCENT=90 --set VICTORY_CARD_BUFFERS_MB=3072 %PRELOAD%
if defined PRELOAD >"%MARK%" echo preloaded
pause
