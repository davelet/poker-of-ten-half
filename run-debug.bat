@echo off
setlocal EnableExtensions

rem Change to the directory containing this script so cargo picks up this project.
cd /d "%~dp0"

rem ---------------------------------------------------------------------
rem Locate cargo.
rem Priority: already on PATH > %CARGO_HOME%\bin > %USERPROFILE%\.cargo\bin
rem ---------------------------------------------------------------------
set "CARGO="
for /f "delims=" %%C in ('where cargo 2^>nul') do (
    if not defined CARGO set "CARGO=%%C"
)
if not defined CARGO if defined CARGO_HOME if exist "%CARGO_HOME%\bin\cargo.exe" (
    set "CARGO=%CARGO_HOME%\bin\cargo.exe"
)
if not defined CARGO if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    set "CARGO=%USERPROFILE%\.cargo\bin\cargo.exe"
)
if not defined CARGO (
    echo [ERROR] cargo not found.
    echo         Install Rust from https://rustup.rs/ then reopen this script.
    pause
    exit /b 9009
)

rem ---------------------------------------------------------------------
rem Locate the GNU toolchain. The default MSVC toolchain needs Visual Studio
rem C++ build tools, which are not installed on this machine.
rem The toolchain is self-contained: it links via its bundled rust-lld and
rem needs no external MinGW installation.
rem ---------------------------------------------------------------------
set "TOOLCHAIN=stable-x86_64-pc-windows-gnu"

rem Resolve the rustup home so the toolchain directory can be checked.
set "RUSTUP_HOME_DIR=%RUSTUP_HOME%"
if not defined RUSTUP_HOME_DIR set "RUSTUP_HOME_DIR=%USERPROFILE%\.rustup"
if not exist "%RUSTUP_HOME_DIR%\toolchains\%TOOLCHAIN%\bin\cargo.exe" (
    echo [ERROR] Toolchain "%TOOLCHAIN%" is not installed.
    echo         Run: rustup toolchain install %TOOLCHAIN%
    pause
    exit /b 9009
)

echo Starting poker-of-ten-half (debug profile)...
echo   cargo     : %CARGO%
echo   toolchain : %TOOLCHAIN%
echo.

"%CARGO%" +%TOOLCHAIN% run
set "RC=%ERRORLEVEL%"

if not "%RC%"=="0" (
    echo.
    echo [ERROR] The game exited with code %RC%.
)

rem Keep the window open so output stays readable after the game exits.
echo.
pause

endlocal & exit /b %RC%
