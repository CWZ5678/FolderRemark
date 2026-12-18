@echo off
setlocal
cd /d "%~dp0"
rustc --edition 2021 --test -C linker=rust-lld -C target-feature=+crt-static -C opt-level=1 src\main.rs -o fr_test.exe
if errorlevel 1 (
  echo Test build failed.
  exit /b 1
)
fr_test.exe
set R=%ERRORLEVEL%
del /q fr_test.exe fr_test.pdb 2>nul
exit /b %R%
