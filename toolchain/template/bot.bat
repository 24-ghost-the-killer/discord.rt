@echo off
rem Tests, builds and starts the bot on Windows, as bot.sh does elsewhere. It needs Docker Desktop, and the compiler
rem that toolchain\install.bat of discord.rt installs.
setlocal
cd /d "%~dp0"
for %%c in (test build run clean) do if "%~1"=="%%c" goto %%c
echo   .\bot.bat test     runs the tests, which need no token
echo   .\bot.bat build    makes the program build\NAME, for x86-64 Linux
echo   .\bot.bat run      builds the bot, and starts it with the token in .env. Ctrl-C stops it
echo   .\bot.bat clean    stops the container that builds
exit /b 2

:test
call :start_builder || exit /b 1
docker exec NAME-build bazel test --color=no --curses=no --noshow_progress --test_output=errors //:bot_test
exit /b %errorlevel%

:build
call :start_builder || exit /b 1
docker exec NAME-build bazel build --color=no --curses=no --noshow_progress //:NAME || exit /b 1
docker exec NAME-build bash -c "cp -fL $(bazel info bazel-bin 2> /dev/null)/NAME /tmp/NAME" || exit /b 1
if not exist build mkdir build
if exist build\NAME del /f /q build\NAME
docker cp --quiet NAME-build:/tmp/NAME build\NAME
exit /b %errorlevel%

:run
rem This must never print the line that it finds.
findstr /r /c:"^DISCORD_TOKEN=[A-Za-z0-9]" .env >nul 2>&1 || (echo Put your bot's token in .env first, as DISCORD_TOKEN=... with no quotes and no spaces.& exit /b 1)
call :build || exit /b 1
docker run --rm --init --interactive --tty --name NAME --platform linux/amd64 --memory 512m --env-file .env -v "%cd%\build\NAME:/bot:ro" discord-rt-toolchain /bot
exit /b %errorlevel%

:clean
docker rm --force NAME-build >nul 2>&1
exit /b 0

rem The container stays, so that the next build is quick.
:start_builder
docker info >nul 2>&1 || (echo Docker isn't running. Start Docker Desktop, and try again.& exit /b 1)
docker volume inspect rattle-toolchain >nul 2>&1 || (echo Run toolchain\install.bat of discord.rt first.& exit /b 1)
docker container inspect NAME-build >nul 2>&1 && exit /b 0
docker run --detach --rm --init --name NAME-build --platform linux/amd64 -v rattle-toolchain:/rattle:ro -v NAME-cache:/root/.cache -v "%cd%:/work" discord-rt-toolchain sh -c "echo common --override_module=rattle=/rattle/rattle > /etc/bazel.bazelrc && exec sleep infinity" >nul
exit /b %errorlevel%
