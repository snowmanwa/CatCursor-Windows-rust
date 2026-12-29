@echo off
setlocal
cd /d "%~dp0"
if not exist build mkdir build
if not defined VCToolsInstallDir (
  for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do call "%%i\VC\Auxiliary\Build\vcvars64.bat"
)
cl /nologo /O2 /std:c++17 /utf-8 /W4 /EHsc /MT /DUNICODE /D_UNICODE /I".." /Fo"build\rig_test.obj" /Fe"build\rig_test.exe" rig_test.cpp /link /SUBSYSTEM:CONSOLE /OPT:REF /OPT:ICF d2d1.lib windowscodecs.lib ole32.lib user32.lib gdi32.lib psapi.lib winmm.lib