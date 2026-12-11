@echo off
setlocal
cd /d "%~dp0"
echo Use an isolated, unlocked Windows x64 VM only. Read README.txt first.
echo Process Monitor captures system-wide events. Do not run on a personal workspace.
echo Microsoft license: https://learn.microsoft.com/sysinternals/license-terms
choice /C YN /N /M "Disposable desktop, elevated console, and accept Sysinternals EULA? [Y/N] "
if errorlevel 2 exit /b 1
if not errorlevel 1 exit /b 1
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -STA -File "%~dp0Verify.ps1" -DisposableDesktop -AcceptProcmonEula
set "code=%errorlevel%"
echo Verification exit code %code%
pause
exit /b %code%
