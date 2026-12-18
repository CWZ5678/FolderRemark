@echo off
rem Build FolderRemark with rustc (no crates, no SDK needed; uses bundled rust-lld + raw-dylib)
setlocal
cd /d "%~dp0"
rustc --edition 2021 -O ^
  -C linker=rust-lld ^
  -C target-feature=+crt-static ^
  -C opt-level=z ^
  -C lto=fat ^
  -C panic=abort ^
  -C strip=symbols ^
  "src\main.rs" -o "FolderRemark.exe"
if errorlevel 1 (
  echo Build FAILED
  exit /b 1
)
echo Built: %~dp0FolderRemark.exe
