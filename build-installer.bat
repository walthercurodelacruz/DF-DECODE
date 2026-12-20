@echo off
setlocal enabledelayedexpansion
title Creador de Instalador de Windows - df-decode v1.1

set "REBUILD=0"
set "NO_PAUSE=0"

:parse_args
if "%~1"=="" goto args_done
if /i "%~1"=="--rebuild" set "REBUILD=1"
if /i "%~1"=="--no-pause" set "NO_PAUSE=1"
shift
goto parse_args
:args_done

set "SCRIPT_DIR=%~dp0"
cd /d "%SCRIPT_DIR%"

echo ===================================================================
echo     CREADOR DE INSTALADOR NATIVO DF-DECODE v1.1 [WINDOWS]
echo ===================================================================
echo/

:: 1. Buscar compilador Inno Setup (ISCC.exe)
set "ISCC="
if exist "%LocalAppData%\Programs\Inno Setup 6\ISCC.exe" set "ISCC=%LocalAppData%\Programs\Inno Setup 6\ISCC.exe"
if "%ISCC%"=="" if exist "C:\Program Files\Inno Setup 6\ISCC.exe" set "ISCC=C:\Program Files\Inno Setup 6\ISCC.exe"
if "%ISCC%"=="" if exist "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" set "ISCC=C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
if "%ISCC%"=="" for /f "delims=" %%I in ('where iscc 2^>nul') do set "ISCC=%%I"

if "%ISCC%"=="" (
    echo [ERROR] No se encontro Inno Setup 6 [ISCC.exe].
    echo Puede instalarlo ejecutando:
    echo     winget install JRSoftware.InnoSetup --silent
    if "%NO_PAUSE%"=="0" pause
    exit /b 1
)

echo [1/2] Compilando Launcher Nativo en Rust (Release)...
if "%REBUILD%"=="1" (
    cargo build --manifest-path "launcher\Cargo.toml" --release
) else if not exist "launcher\target\release\df-decode-launcher.exe" (
    cargo build --manifest-path "launcher\Cargo.toml" --release
)
if errorlevel 1 (
    echo [ERROR] Fallo la compilacion del launcher en Rust.
    if "%NO_PAUSE%"=="0" pause
    exit /b 1
)

echo [2/2] Generando instalador con Inno Setup 6...
"%ISCC%" "installer.iss"
if errorlevel 1 (
    echo [ERROR] Fallo Inno Setup al compilar installer.iss.
    if "%NO_PAUSE%"=="0" pause
    exit /b 1
)

echo/
echo [OK] Instalador generado en: dist-installer\df-decode-setup-1.1.0.exe
if "%NO_PAUSE%"=="0" pause
exit /b 0
