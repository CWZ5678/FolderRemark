@echo off
rem Build FolderRemarkContext.dll (Win11/26H2 modern context menu IExplorerCommand)
setlocal
cd /d "%~dp0"
rustc --edition 2021 -O --crate-type cdylib ^
  -C linker=rust-lld ^
  -C target-feature=+crt-static ^
  -C opt-level=z ^
  -C lto=fat ^
  -C panic=abort ^
  -C strip=symbols ^
  "src\lib.rs" -o "FolderRemarkContext.dll"
if errorlevel 1 (
  echo Build FAILED
  exit /b 1
)
echo Built: %~dp0FolderRemarkContext.dll
