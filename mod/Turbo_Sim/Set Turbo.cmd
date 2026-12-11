@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "turboFile=%~dp0turbo.txt"
echo Turbo Sim - background AI drafts in Simple mode
echo.
if exist "%turboFile%" (
    echo Current turbo.txt setting
    type "%turboFile%"
) else (
    echo No turbo.txt found. Turbo is off.
)
echo.
echo 1. Turbo on - random legal picks
echo 2. Turbo off - normal AI drafts
echo.
set "answer="
set /p "answer=Choose 1 or 2, or press Enter to cancel: "
setlocal EnableDelayedExpansion
if "!answer!"=="1" goto turboOn
if "!answer!"=="2" goto turboOff
exit /b 0

:turboOn
endlocal
set "mode=on"
goto save

:turboOff
endlocal
set "mode=off"

:save
(
    <nul set /p "=%mode%"
    echo.
) >"%turboFile%"
set "saved="
set /p "saved="<"%turboFile%"
setlocal EnableDelayedExpansion
if not "!saved!"=="!mode!" (
    echo Could not save turbo.txt. Check folder permissions.
    pause
    exit /b 1
)
echo Turbo set to %mode%. Restart the game to apply.
pause
exit /b 0
