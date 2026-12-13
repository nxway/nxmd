@echo off
setlocal
set "locator=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
"%locator%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath > toolchain.txt
set /p compiler=<toolchain.txt
if not defined compiler exit /b 1
call "%compiler%\VC\Auxiliary\Build\vcvars64.bat"
if errorlevel 1 exit /b 2
cl /nologo /W4 /EHsc /std:c++17 /DUNICODE /D_UNICODE zone\probe.cpp /Fe:probe.exe /link ole32.lib user32.lib shell32.lib advapi32.lib uuid.lib
if errorlevel 1 exit /b 3
