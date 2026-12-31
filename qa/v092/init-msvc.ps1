# Import the same MSVC x64 toolchain and static CRT as the previous release.
$ErrorActionPreference='Stop'
$vswhere=Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs=(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1)
if(!$vs){throw 'MSVC C++ tools unavailable'}
$vcvars=Join-Path $vs 'VC/Auxiliary/Build/vcvars64.bat'
$batch=Join-Path $env:RUNNER_TEMP 'catcursor-v092-msvc.cmd'
@('@echo off', ('call "'+$vcvars+'" >nul'), 'if errorlevel 1 exit /b 1', 'set') | Set-Content -Encoding ascii $batch
$lines=& cmd.exe /d /c $batch
if($LASTEXITCODE -ne 0){throw 'MSVC initialization failed'}
foreach($line in $lines){if($line -match '^([^=]+)=(.*)$'){[Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process')}}
$env:RUSTFLAGS='-C target-feature=+crt-static'
