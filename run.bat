@echo off
setlocal EnableExtensions EnableDelayedExpansion

rem =====================================================================
rem  poker-of-ten-half —— 一键启动脚本
rem
rem  双击           : 以 debug 模式启动（编译快，适合开发）
rem  run.bat release: 以 release 模式启动（运行流畅，首次编译较慢）
rem  run.bat -h    : 显示帮助
rem
rem  与 run-debug.bat 的区别：这个脚本额外做了环境自愈
rem  （CARGO_HOME / RUSTUP_HOME / BEVY_ASSET_ROOT 缺失时自动补），
rem  并支持 release 模式。
rem =====================================================================

cd /d "%~dp0"

set "PROFILE=debug"
if /i "%~1"=="release" set "PROFILE=release"
if /i "%~1"=="-h"    goto :usage
if /i "%~1"=="--help" goto :usage
if /i "%~1"=="help"  goto :usage

rem ---------------------------------------------------------------------
rem 1) 补齐 CARGO_HOME / RUSTUP_HOME（本机 Rust 装在 E: 盘）
rem ---------------------------------------------------------------------
if not defined CARGO_HOME if exist "E:\development-programs\.config\.cargo\bin\cargo.exe" (
    set "CARGO_HOME=E:\development-programs\.config\.cargo"
    echo [info] CARGO_HOME 缺失，已使用 E:\development-programs\.config\.cargo
)
if not defined RUSTUP_HOME if exist "E:\development-programs\.config\.rustup\toolchains" (
    set "RUSTUP_HOME=E:\development-programs\.config\.rustup"
    echo [info] RUSTUP_HOME 缺失，已使用 E:\development-programs\.config\.rustup
)

rem ---------------------------------------------------------------------
rem 2) 资源根目录：直接跑 exe 时 Bevy 会回退到 exe 目录而找不到 assets/，
rem    这里显式指到项目根，cargo run 下同样有效
rem ---------------------------------------------------------------------
set "BEVY_ASSET_ROOT=%~dp0"

rem ---------------------------------------------------------------------
rem 3) 定位 cargo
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
    echo [ERROR] 找不到 cargo。
    echo         请先安装 Rust（https://rustup.rs），然后重新打开本窗口。
    pause
    exit /b 9009
)

rem ---------------------------------------------------------------------
rem 4) 选择工具链：本机 MSVC 缺 link.exe，优先 GNU
rem ---------------------------------------------------------------------
set "TOOLCHAIN=stable-x86_64-pc-windows-gnu"
set "RUSTUP_HOME_DIR=%RUSTUP_HOME%"
if not defined RUSTUP_HOME_DIR set "RUSTUP_HOME_DIR=%USERPROFILE%\.rustup"
if not exist "%RUSTUP_HOME_DIR%\toolchains\%TOOLCHAIN%\bin\cargo.exe" (
    echo [warn] 未找到 %TOOLCHAIN%，改用默认工具链。
    set "TOOLCHAIN="
)

rem ---------------------------------------------------------------------
rem 5) 启动
rem ---------------------------------------------------------------------
echo ==========================================================
echo  poker-of-ten-half  ^|  %PROFILE% 模式
echo  cargo     : %CARGO%
if defined TOOLCHAIN echo  toolchain : %TOOLCHAIN%
echo  assets    : %BEVY_ASSET_ROOT%
echo ==========================================================
echo.

if /i "%PROFILE%"=="release" (
    if defined TOOLCHAIN (
        "%CARGO%" +%TOOLCHAIN% run --release
    ) else (
        "%CARGO%" run --release
    )
) else (
    if defined TOOLCHAIN (
        "%CARGO%" +%TOOLCHAIN% run
    ) else (
        "%CARGO%" run
    )
)
set "RC=%ERRORLEVEL%"

echo.
if "%RC%"=="0" (
    echo [ok] 游戏正常退出。
    echo      本窗口 5 秒后自动关闭。
    timeout /t 5 >nul
) else (
    echo [ERROR] 启动失败，退出码 %RC%。
    echo         滚动上方日志查看具体报错。
    pause
)
endlocal & exit /b %RC%

:usage
echo 用法:
echo   run.bat            以 debug 模式启动（默认）
echo   run.bat release    以 release 模式启动
echo   run.bat -h         显示本帮助
echo.
echo 提示: debug 首次编译约 2 分钟；release 首次编译约 5~8 分钟。
timeout /t 3 >nul
exit /b 0