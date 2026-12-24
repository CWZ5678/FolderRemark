@echo off
rem Build ArkeNoteHint.exe (Rust native plugin, no crates, rustc + rust-lld + raw-dylib)
setlocal
cd /d "%~dp0"
rustc --edition 2021 -O ^
  -C linker=rust-lld ^
  -C target-feature=+crt-static ^
  -C debuginfo=0 ^
  -C opt-level=3 ^
  -C lto=fat ^
  -C panic=abort ^
  -C strip=symbols ^
  "ArkeNoteHint.rs" -o "ArkeNoteHint.exe"
if errorlevel 1 (
  echo Build FAILED
  exit /b 1
)
if exist "ArkeNoteHint.pdb" del /q "ArkeNoteHint.pdb"
echo Built: %~dp0ArkeNoteHint.exe
