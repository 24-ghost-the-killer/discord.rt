@echo off
rem Builds, tests and starts the bot on Windows, as run.sh does elsewhere. It needs Docker Desktop, and Rattle's compiler.
rem
rem   .\run.bat          builds the bot, and starts it with the token in .env. Ctrl-C stops it
rem   .\run.bat always   the same, but in the background, and again after a crash. docker stop NAME ends it
rem   .\run.bat test     runs the tests, which need no token
rem   .\run.bat build    only builds it
rem   .\run.bat stop     stops the build container, which otherwise stays so that the next build is quick
setlocal
cd /d "%~dp0"
if "%~1"=="" goto run
for %%c in (always test build stop) do if "%~1"=="%%c" goto %%c
echo Use .\run.bat alone, or with always, test, build or stop.
exit /b 2

:test
call :start_builder || exit /b 1
docker exec NAME-build bazel test --experimental_convenience_symlinks=ignore --build_tests_only --color=no --curses=no --noshow_progress --test_output=errors //:bot_test || exit /b 1
docker exec NAME-build bash -c "grep -E '^ok|passed, ' $(bazel info bazel-testlogs 2> /dev/null)/bot_test/test.log"
exit /b %errorlevel%

:build
call :start_builder || exit /b 1
docker exec NAME-build bazel build --experimental_convenience_symlinks=ignore --color=no --curses=no --noshow_progress //:NAME || exit /b 1
docker exec NAME-build bash -c "cp -fL $(bazel info bazel-bin 2> /dev/null)/NAME /tmp/NAME" || exit /b 1
if not exist build mkdir build
if exist build\NAME del /f /q build\NAME
docker cp --quiet NAME-build:/tmp/NAME build\NAME
exit /b %errorlevel%

:run
call :prepare || exit /b 1
docker run --rm --interactive --tty --init --name NAME --platform linux/amd64 --memory 512m --user 1000:1000 --env-file .env -v "%cd%\build\NAME:/bot:ro" -v "%cd%\data:/data" discord-rt-toolchain /bot
exit /b %errorlevel%

rem Discord allows 1000 logins a day, so the bot doesn't start again without an end.
:always
call :prepare || exit /b 1
docker run --detach --restart on-failure:10 --ulimit core=0 --init --name NAME --platform linux/amd64 --memory 512m --user 1000:1000 --env-file .env -v "%cd%\build\NAME:/bot:ro" -v "%cd%\data:/data" discord-rt-toolchain /bot
exit /b %errorlevel%

:stop
docker stop NAME-build >nul 2>&1
exit /b 0

:prepare
rem This must never print the line that it finds.
findstr /r /c:"^DISCORD_TOKEN=[A-Za-z0-9]" .env >nul 2>&1 || (echo Put your bot's token in .env first, as DISCORD_TOKEN=... with no quotes and no spaces.& exit /b 1)
for /f %%i in ('docker container inspect --format {{.State.Running}} NAME 2^>nul') do if "%%i"=="true" (echo The bot is running already. docker stop NAME ends it.& exit /b 1)
call :build || exit /b 1
if not exist data mkdir data
rem One that ran in the background before and has ended still has the name.
docker rm NAME >nul 2>&1
exit /b 0

:start_builder
docker info >nul 2>&1 || (echo Docker isn't running. Start Docker Desktop, and try again.& exit /b 1)
docker volume inspect rattle-toolchain >nul 2>&1 || goto no_compiler
docker image inspect discord-rt-toolchain >nul 2>&1 || goto no_compiler
docker container inspect NAME-build >nul 2>&1 && exit /b 0
docker run --detach --rm --init --name NAME-build --platform linux/amd64 -v rattle-toolchain:/rattle:ro -v NAME-cache:/root/.cache -v "%cd%:/work" discord-rt-toolchain sh -c "echo common --override_module=rattle=/rattle/rattle > /etc/bazel.bazelrc && exec sleep infinity" >nul
exit /b %errorlevel%

:no_compiler
echo Rattle's compiler is missing. Step 1 of this page installs it:
echo https://github.com/discord-rt/discord.rt/blob/main/docs/SETUP.md
exit /b 1
