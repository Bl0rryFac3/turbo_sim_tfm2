@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "turboFile=%~dp0turbo.txt"
echo Turbo Sim - background AI drafts in Simple mode
echo This sets F8 for Fast mode. Keep game replays uses the game AI.
echo Change F6 on the title screen and restart to switch modes.
echo.
if exist "%turboFile%" (
    echo Current turbo.txt setting
    type "%turboFile%"
) else (
    echo No turbo.txt found. Turbo is off.
)
echo.
echo 1. Full Turbo - random legal choices throughout eligible drafts
echo 2. Faster Days - normal AI drafts
echo 3. Smart Turbo - random legal choices only in the middle
echo.
set "answer="
set /p "answer=Choose 1, 2 or 3, or press Enter to cancel: "
setlocal EnableDelayedExpansion
if "!answer!"=="1" goto turboOn
if "!answer!"=="2" goto turboOff
if "!answer!"=="3" goto turboSmart
exit /b 0

:turboSmart
endlocal
set "mode=smart"
goto save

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
echo Saved turbo.txt with %mode%. Restart the game to apply.
pause
exit /b 0
