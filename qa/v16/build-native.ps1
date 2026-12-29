[CmdletBinding()]
param([string]$Upstream = (Join-Path $PSScriptRoot 'upstream'), [string]$OutDir = (Join-Path $PSScriptRoot 'build'))
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$commit = '7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d'
$remote = 'https://github.com/libook/CatCursor-Windows.git'
$Upstream = [IO.Path]::GetFullPath($Upstream); $OutDir = [IO.Path]::GetFullPath($OutDir)
function CheckExit([string]$step) { if ($LASTEXITCODE -ne 0) { throw "$step exited with $LASTEXITCODE" } }
if (!(Test-Path $Upstream)) {
    & git init --quiet $Upstream; CheckExit 'git init'
    & git -C $Upstream remote add origin $remote; CheckExit 'git remote add'
    & git -C $Upstream fetch --depth=1 origin $commit; CheckExit 'git fetch pinned commit'
    & git -C $Upstream checkout --detach $commit; CheckExit 'git checkout pinned commit'
}
$actual = (& git -C $Upstream rev-parse HEAD).Trim(); CheckExit 'git rev-parse'
if ($actual -ne $commit) { throw "Upstream must be original pinned commit $commit; found $actual" }
# Fail closed on modifications; never silently restore/change an existing checkout.
& git -C $Upstream diff --exit-code HEAD -- src/rig src/graphics.h src/clips.h; CheckExit 'original header checkout clean'
$dirty=@(& git -C $Upstream status --porcelain --untracked-files=all -- src/rig src/graphics.h src/clips.h); CheckExit 'original header status'; if ($dirty.Count -gt 0) { throw 'Original src/rig checkout has untracked or modified files' }
$rig = Join-Path $Upstream 'src/rig'; if (!(Test-Path (Join-Path $rig 'rig_engine.h'))) { throw 'missing upstream rig' }
if (!$env:VCToolsInstallDir -or $env:VSCMD_ARG_TGT_ARCH -ne 'x64') {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
    if (!(Test-Path $vswhere)) { throw 'Visual Studio Installer/vswhere missing' }
    $vs = (& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1)
    if (!$vs) { throw 'MSVC x64 tools not installed' }
    $vcvars = Join-Path $vs 'VC/Auxiliary/Build/vcvars64.bat'
    $batch = Join-Path $env:RUNNER_TEMP 'catcursor-msvc-env.cmd'
    @('@echo off', ('call "' + $vcvars + '" >nul'), 'if errorlevel 1 exit /b 1', 'set') | Set-Content -Encoding ascii $batch
    $lines = & cmd.exe /d /c $batch; CheckExit 'vcvars64'
    Remove-Item -LiteralPath $batch -Force
    foreach($line in $lines) { if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process') } }
}
if ($env:VSCMD_ARG_TGT_ARCH -ne 'x64') { throw 'MSVC x64 toolchain not initialized' }
$cl=(Get-Command cl.exe -ErrorAction Stop).Source
if ($cl -notmatch '[\\/]MSVC[\\/]') { throw "not Visual C++ compiler: $cl" }
New-Item -ItemType Directory -Force $OutDir | Out-Null
$source=Join-Path $PSScriptRoot 'native_truth.cpp';$obj=Join-Path $OutDir 'native_truth.obj';$exe=Join-Path $OutDir 'native_truth.exe'
# Same upstream native/build.cmd flags; explicitly force FP precise and x64.
$flags=@('/nologo','/Bv','/O2','/std:c++17','/utf-8','/W4','/EHsc','/MT','/fp:precise','/DUNICODE','/D_UNICODE',('/I'+$rig),('/Fo'+$obj),('/Fe'+$exe),$source,'d2d1.lib','gdi32.lib','user32.lib','ole32.lib','windowscodecs.lib','/link','/SUBSYSTEM:CONSOLE','/MACHINE:X64','/OPT:REF','/OPT:ICF')
# Keep compiler version visible in log/artifact. Tee writes the same output seen in CI.
& $cl @flags 2>&1 | Tee-Object -FilePath (Join-Path $OutDir 'msvc-build.log'); CheckExit 'MSVC native build'
if (!(Test-Path $exe)) { throw 'missing native MSVC binary' }
$headers=Get-ChildItem $rig -Recurse -File | Where-Object {$_.Extension -in '.h','.hpp'} | Sort-Object FullName | ForEach-Object {[ordered]@{path=$_.FullName.Substring($rig.Length+1).Replace('\','/');sha256=(Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}}
[ordered]@{upstream_commit=$commit;upstream_repository=$remote;compiler_path=$cl;compiler_file_version=(Get-Item $cl).VersionInfo.FileVersion;compiler_sha256=(Get-FileHash $cl -Algorithm SHA256).Hash.ToLowerInvariant();toolchain_arch=$env:VSCMD_ARG_TGT_ARCH;flags=$flags;source_sha256=(Get-FileHash $source -Algorithm SHA256).Hash.ToLowerInvariant();binary_sha256=(Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant();headers=$headers}|ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8 (Join-Path $OutDir 'native-build.json')
Write-Output "MSVC x64 reference: $exe"
