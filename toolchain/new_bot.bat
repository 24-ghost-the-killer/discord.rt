@echo off
rem Makes a project for a new bot, with two commands and a test. Run install.bat first.
rem
rem   toolchain\new_bot.bat ..\my_bot
rem
rem The folder's name is the bot's name, and there must be nothing in it.
setlocal
if "%~1"=="" (echo usage: toolchain\new_bot.bat FOLDER& exit /b 1)
set "folder=%~f1"
if "%folder:~-1%"=="\" set "folder=%folder:~0,-1%"
for %%i in ("%folder%") do set "name=%%~nxi"
cd /d "%~dp0.."
docker info >nul 2>&1 || (echo Docker isn't running. Start Docker Desktop, and try again.& exit /b 1)
docker image inspect discord-rt-toolchain >nul 2>&1 || (echo Run toolchain\install.bat first.& exit /b 1)
for /f "delims=" %%i in ('dir /b /a "%folder%" 2^>nul') do (echo There is something in "%folder%" already.& exit /b 1)

rem new_bot.sh does the work, in a container. Docker then copies the project out of it.
docker rm --force discord-rt-new >nul 2>&1
docker run --name discord-rt-new --platform linux/amd64 -v "%cd%:/discord.rt:ro" discord-rt-toolchain bash /discord.rt/toolchain/new_bot.sh --windows "/new/%name%" >nul || goto failed
if not exist "%folder%" mkdir "%folder%" || goto failed
docker cp --quiet "discord-rt-new:/new/%name%/." "%folder%" || goto failed
docker rm discord-rt-new >nul

echo The bot is in %folder%. Next:
echo   cd "%folder%"
echo   .\bot.bat test    (needs no token. The first time takes some minutes)
echo   .\bot.bat run     (after you put the token in .env)
exit /b 0

:failed
docker rm --force discord-rt-new >nul 2>&1
exit /b 1
