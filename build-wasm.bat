@echo off
setlocal EnableExtensions

rem Build the WebAssembly version into .\web\
rem Requires: rustup target wasm32-unknown-unknown, wasm-bindgen-cli 0.2.130

cd /d "%~dp0"

set "WASM_BINDGEN_VERSION=0.2.130"

where rustup >nul 2>nul
if errorlevel 1 (
    echo [error] rustup not found in PATH.
    exit /b 1
)

rustup target add wasm32-unknown-unknown
if errorlevel 1 exit /b 1

where wasm-bindgen >nul 2>nul
if errorlevel 1 (
    echo [error] wasm-bindgen-cli not found. Install it with:
    echo   cargo install wasm-bindgen-cli --version %WASM_BINDGEN_VERSION% --locked
    exit /b 1
)

for /f "tokens=3" %%v in ('wasm-bindgen --version') do set "FOUND_VERSION=%%v"
if /i not "%FOUND_VERSION%"=="%WASM_BINDGEN_VERSION%" (
    echo [error] wasm-bindgen-cli version mismatch: found %FOUND_VERSION%, expected %WASM_BINDGEN_VERSION%.
    echo   cargo install wasm-bindgen-cli --version %WASM_BINDGEN_VERSION% --locked --force
    exit /b 1
)

cargo build --release --locked --target wasm32-unknown-unknown
if errorlevel 1 exit /b 1

if not exist web mkdir web
wasm-bindgen --target web --out-dir web --out-name poker-of-ten-half ^
    target\wasm32-unknown-unknown\release\poker-of-ten-half.wasm
if errorlevel 1 exit /b 1

copy /Y index.html web\index.html >nul
if exist web\assets rmdir /S /Q web\assets
xcopy /E /I /Q /Y assets web\assets >nul
type nul > web\.nojekyll

echo.
echo [ok] Web build generated in .\web\
echo      Serve it locally, e.g.:
echo        python -m http.server 8080 --directory web
echo      then open http://localhost:8080/
exit /b 0
