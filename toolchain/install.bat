@echo off
rem Installs the pinned Rattle compiler and sources in a Docker volume, in minutes. It needs Docker Desktop.
rem
rem The compiler is an unofficial copy, since Anthropic publishes none. It is only installed if its hash is the one in
rem versions.env.
setlocal
cd /d "%~dp0"
docker info >nul 2>&1 || (echo Docker isn't running. Start Docker Desktop, and try again.& exit /b 1)
set "system="
for /f %%i in ('docker info --format {{.OSType}}') do set "system=%%i"
if not "%system%"=="linux" (echo Docker is set to Windows containers. Right-click its icon, and choose "Switch to Linux containers".& exit /b 1)

echo Getting the compiler. This takes some minutes, and shows little.
docker build --quiet --platform linux/amd64 -t discord-rt-toolchain . >nul || exit /b 1
docker volume create rattle-toolchain >nul || exit /b 1
docker run --rm --init --platform linux/amd64 -v rattle-toolchain:/rattle -v "%cd%:/toolchain:ro" discord-rt-toolchain bash /toolchain/install_inside.sh || exit /b 1
echo The compiler is ready. Make a bot with: toolchain\new_bot.bat ..\my_bot
