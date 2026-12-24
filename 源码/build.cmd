@echo off
rem Build FolderRemark with rustc - pure Rust zero crates, rust-lld + raw-dylib, optional icon resource
setlocal
cd /d "%~dp0"

set "RC_EXE="
where rc.exe >nul 2>nul
if not errorlevel 1 set "RC_EXE=rc.exe"
if defined RC_EXE goto :rc_found

for /f "delims=" %%D in ('dir /b /ad /o-n "C:\Program Files (x86)\Windows Kits\10\bin\10.*" 2^>nul') do (
  if not defined RC_EXE if exist "C:\Program Files (x86)\Windows Kits\10\bin\%%D\x64\rc.exe" set "RC_EXE=C:\Program Files (x86)\Windows Kits\10\bin\%%D\x64\rc.exe"
)
if defined RC_EXE goto :rc_found
if exist "D:\Tools\msix-tools\bin\rc.exe" set "RC_EXE=D:\Tools\msix-tools\bin\rc.exe"
if defined RC_EXE goto :rc_found
goto :build_no_icon

:rc_found
if not exist "%~dp0icon.ico" goto :build_no_icon
if not exist "%~dp0icon.rc" goto :build_no_icon
set "RES_FILE=%~dp0icon.res"
"%RC_EXE%" /nologo /fo "%RES_FILE%" "%~dp0icon.rc"
if errorlevel 1 (
  echo Icon resource compile FAILED
  exit /b 1
)
goto :build_with_icon

:build_no_icon
echo [INFO] icon resource skipped - building exe without custom icon.
rustc --edition 2021 -O -C linker=rust-lld -C target-feature=+crt-static -C opt-level=3 -C lto=fat -C panic=abort -C strip=symbols "src\main.rs" -o "FolderRemark.exe"
goto :finish

:build_with_icon
rustc --edition 2021 -O -C linker=rust-lld -C target-feature=+crt-static -C opt-level=3 -C lto=fat -C panic=abort -C strip=symbols "-C" "link-arg=%RES_FILE%" "src\main.rs" -o "FolderRemark.exe"
goto :finish

:finish
set "BUILD_ERR=%ERRORLEVEL%"
del /q "%~dp0icon.res" "%~dp0FolderRemark.pdb" 2>nul
if not "%BUILD_ERR%"=="0" (
  echo Build FAILED
  exit /b %BUILD_ERR%
)
echo Built: %~dp0FolderRemark.exe