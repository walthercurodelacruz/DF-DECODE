@echo off
setlocal
title df-decode Desktop Launcher (Rust Native)

set "SCRIPT_DIR=%~dp0"
cd /d "%SCRIPT_DIR%"

set "LAUNCHER_EXE=%SCRIPT_DIR%launcher\target\release\df-decode-launcher.exe"

if not exist "%LAUNCHER_EXE%" (
    echo [!] Compilando launcher nativo de df-decode en Rust...
    cargo build --manifest-path "%SCRIPT_DIR%launcher\Cargo.toml" --release
    if errorlevel 1 (
        echo [ERROR] No se pudo compilar el launcher. Verifique la instalacion de Rust.
        pause
        exit /b 1
    )
)

start "" "%LAUNCHER_EXE%" %*
exit /b 0
