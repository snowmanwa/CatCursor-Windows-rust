[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$Upstream,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$commit='1fa709d38b43c91bc812a41a4413201d40fef061'
$Upstream=[IO.Path]::GetFullPath($Upstream);$OutDir=[IO.Path]::GetFullPath($OutDir)
function CheckExit([string]$step){if($LASTEXITCODE -ne 0){throw "$step exited $LASTEXITCODE"}}
if(!(Test-Path $Upstream)){
  & git init --quiet $Upstream;CheckExit 'git init'
  & git -C $Upstream remote add origin 'https://github.com/libook/CatCursor-Windows.git';CheckExit 'remote add'
  & git -C $Upstream fetch --depth=1 origin $commit;CheckExit 'fetch v1.9.0 commit'
  & git -C $Upstream checkout --detach $commit;CheckExit 'checkout v1.9.0'
}
$actual=(& git -C $Upstream rev-parse HEAD).Trim();CheckExit 'v1.9 rev-parse'
if($actual -ne $commit){throw "v1.9 upstream pin mismatch: $actual"}
& git -C $Upstream diff --exit-code HEAD -- src spec/generated;CheckExit 'v1.9 original source and pack pristine'
$dirty=@(& git -C $Upstream status --porcelain --untracked-files=all -- src spec/generated);CheckExit 'v1.9 source status'
if($dirty.Count -gt 0){throw 'untracked/modified v1.9 source or generated asset files'}
if(!$env:VCToolsInstallDir -or $env:VSCMD_ARG_TGT_ARCH -ne 'x64'){
  $vswhere=Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
  $vs=(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1)
  if(!$vs){throw 'MSVC x64 unavailable'}
  $vcvars=Join-Path $vs 'VC/Auxiliary/Build/vcvars64.bat'
  $batch=Join-Path $env:RUNNER_TEMP 'catcursor-v09-v19-msvc.cmd'
  @('@echo off',('call "'+$vcvars+'" >nul'),'if errorlevel 1 exit /b 1','set') | Set-Content -Encoding ascii $batch
  $lines=& cmd.exe /d /c $batch;CheckExit 'vcvars64'
  foreach($line in $lines){if($line -match '^([^=]+)=(.*)$'){[Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process')}}
}
if($env:VSCMD_ARG_TGT_ARCH -ne 'x64'){throw 'MSVC x64 not initialized'}
$cl=(Get-Command cl.exe -ErrorAction Stop).Source
if($cl -notmatch '[\\/]MSVC[\\/]'){throw "not MSVC: $cl"}
New-Item -ItemType Directory -Force $OutDir|Out-Null
$qaSrc=Join-Path $OutDir 'qa-src'
& python (Join-Path $PSScriptRoot 'prepare-reference-v19.py') $Upstream $qaSrc;CheckExit 'prepare v1.9 observation copy'
$resource=Join-Path $OutDir 'qa_pack.res'
Push-Location $qaSrc
try{& rc.exe /nologo /fo $resource qa_pack.rc;CheckExit 'embedded production wrapper resource'}finally{Pop-Location}
$source=Join-Path $PSScriptRoot 'native-v19-truth.cpp'
$exe=Join-Path $OutDir 'native_v19_truth.exe'
$flags=@('/nologo','/Bv','/O2','/std:c++17','/utf-8','/W4','/wd4838','/wd4244','/EHsc','/MT','/fp:precise','/DUNICODE','/D_UNICODE',('/I'+$qaSrc),('/Fo'+$OutDir+'\'),('/Fe'+$exe),$source,(Join-Path $qaSrc 'third_party/miniz_tinfl.c'),$resource,'d2d1.lib','gdi32.lib','user32.lib','ole32.lib','windowscodecs.lib','shell32.lib','advapi32.lib','shcore.lib','uuid.lib','psapi.lib','winmm.lib','/link','/SUBSYSTEM:CONSOLE','/MACHINE:X64','/OPT:REF','/OPT:ICF')
& $cl @flags 2>&1 | Tee-Object (Join-Path $OutDir 'msvc-build.log');CheckExit 'new C++ production reference build'
if(!(Test-Path $exe)){throw 'missing native v1.9 MSVC executable'}
$headers=Get-ChildItem (Join-Path $Upstream 'src') -Recurse -File|Where-Object {$_.Extension -in '.h','.hpp'}|Sort-Object FullName|ForEach-Object {[ordered]@{path=$_.FullName.Substring((Join-Path $Upstream 'src').Length+1).Replace('\','/');sha256=(Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}}
[ordered]@{upstream_commit=$commit;toolchain_arch=$env:VSCMD_ARG_TGT_ARCH;compiler_path=$cl;compiler_sha256=(Get-FileHash $cl -Algorithm SHA256).Hash.ToLowerInvariant();flags=$flags;source_sha256=(Get-FileHash $source -Algorithm SHA256).Hash.ToLowerInvariant();binary_sha256=(Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant();headers=$headers;reference_adapter=(Get-Content -Raw (Join-Path $OutDir 'reference-adapter-v19.json')|ConvertFrom-Json)}|ConvertTo-Json -Depth 7|Set-Content -Encoding utf8 (Join-Path $OutDir 'native-build-v19.json')
# Forbid CATCURSOR_CATPACK_PATH fallback: resource-bearing reference must use pinned embedded pack.
$env:CATCURSOR_CATPACK_PATH=$null;$env:CATCURSOR_DISABLE_CAPABILITIES=$null
& $exe metadata|Set-Content -Encoding utf8 (Join-Path $OutDir 'clip-metadata-v19.csv');CheckExit 'v1.9 production metadata'
