# Import native target MSVC toolchain and static CRT. x64 default preserves historical jobs.
param([ValidateSet('x64','arm64')][string]$TargetArch='x64')
$ErrorActionPreference='Stop'
$vswhere=Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$component=if($TargetArch -eq 'arm64'){'Microsoft.VisualStudio.Component.VC.Tools.ARM64'}else{'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'}
$vs=(& $vswhere -latest -products '*' -requires $component -property installationPath | Select-Object -First 1)
if(!$vs){throw 'MSVC C++ tools unavailable'}
$vcvars=Join-Path $vs 'VC/Auxiliary/Build/vcvarsall.bat'
$vcarg=if($TargetArch -eq 'arm64' -and [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -eq 'X64'){'amd64_arm64'}else{$TargetArch}
$batch=Join-Path $env:RUNNER_TEMP 'catcursor-v092-msvc.cmd'
@('@echo off', ('call "'+$vcvars+'" '+$vcarg+' >nul'), 'if errorlevel 1 exit /b 1', 'set') | Set-Content -Encoding ascii $batch
$lines=& cmd.exe /d /c $batch
if($LASTEXITCODE -ne 0){throw 'MSVC initialization failed'}
foreach($line in $lines){if($line -match '^([^=]+)=(.*)$'){[Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process')}}
$target=if($TargetArch -eq 'arm64'){'aarch64-pc-windows-msvc'}else{'x86_64-pc-windows-msvc'}
rustup target add $target
if($LASTEXITCODE -ne 0){throw 'Rust target setup failed'}
$env:RUSTFLAGS='-C target-feature=+crt-static'
