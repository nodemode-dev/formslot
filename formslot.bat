@echo off
setlocal
set "HERE=%~dp0"

set "TARGET=%HERE%target"
if not defined CARGO_TARGET_DIR goto located
pushd "%HERE%"
for %%I in ("%CARGO_TARGET_DIR%") do set "TARGET=%%~fI"
popd
:located
set "BIN=%TARGET%\release\formslot-cli.exe"

where cargo >nul 2>nul || goto nocargo
if exist "%BIN%" goto check
echo First run: building formslot. This takes a few minutes and only happens once. 1>&2
goto build

:check
powershell -NoProfile -Command "$ErrorActionPreference = 'Stop'; Set-Location -LiteralPath $env:HERE; $built = (Get-Item -LiteralPath $env:BIN).LastWriteTimeUtc; $files = @(Get-ChildItem -LiteralPath cli, core, data, plugin -Recurse -File) + @(Get-Item -LiteralPath Cargo.toml, Cargo.lock); if ($files | Where-Object { $_.Name -ne 'HASHOUT_LOG.md' -and $_.LastWriteTimeUtc -gt $built }) { exit 1 }" <nul >nul 2>nul
if not errorlevel 1 goto run

:build
pushd "%HERE%"
cargo build -q --release --locked -p formslot-cli 1>&2
set "FAILED=%errorlevel%"
popd
if "%FAILED%"=="0" goto run
if not exist "%BIN%" exit /b 1
echo The build failed, so this runs the formslot that was built before. 1>&2
goto run

:nocargo
if exist "%BIN%" goto run
echo Rust is required: https://rustup.rs. Then run formslot_oc_install.bat 1>&2
exit /b 1

:run
"%BIN%" %*
exit /b %errorlevel%
