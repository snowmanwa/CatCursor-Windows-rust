[CmdletBinding()]
param(
  [Parameter(Mandatory=$true)][string]$LegacyExe,
  [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$LegacySha256,
  [Parameter(Mandatory=$true)][string]$CandidateExe,
  [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$CandidateSha256,
  [Parameter(Mandatory=$true)][string]$OutDir,
  [string]$CandidateZip='',
  [ValidateRange(0,14)][int]$Coat=14,
  [ValidateSet('55','78','116')][int]$Size=55,
  [ValidateRange(10,7200)][int]$MonitorSeconds=60,
  [ValidateRange(1,10)][int]$SampleSeconds=1,
  [ValidateRange(60,1800)][int]$BakeTimeoutSeconds=900,
  [switch]$RequirePerformanceGate
)
# Same Windows host, same selected normal-mode coat/size and built-in
# controlled black/78 trajectories. Each run gets a new exclusive profile.
# This is actual production exe testing, not the L1 eval-pack benchmark.
$ErrorActionPreference='Stop'
$root=[IO.Path]::GetFullPath($OutDir)
if(Test-Path $root){throw 'Output directory must not exist'}
$LegacyExe=(Resolve-Path $LegacyExe).Path
$CandidateExe=(Resolve-Path $CandidateExe).Path
if($CandidateZip){$CandidateZip=(Resolve-Path $CandidateZip).Path}
if($LegacySha256.ToLowerInvariant() -ne '7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e'){throw 'This comparison is pinned to the published v0.8.1 native EXE SHA'}
if($LegacySha256 -eq $CandidateSha256){throw 'Candidate and old EXE SHA must differ'}
New-Item -ItemType Directory -Path $root|Out-Null
$legacyRoot=Join-Path $root 'legacy-v081'
$candidateRoot=Join-Path $root 'candidate-v09'
$harness=Join-Path $PSScriptRoot 'perf-app.ps1'
& $harness -Exe $LegacyExe -ExpectedSha256 $LegacySha256 -OutDir $legacyRoot -Coat $Coat -Size $Size -MonitorSeconds $MonitorSeconds -SampleSeconds $SampleSeconds -BakeTimeoutSeconds $BakeTimeoutSeconds -LegacyV081
$legacyPack=Get-Content (Join-Path $legacyRoot 'baked-ready-normal/baked-pack.json') -Raw|ConvertFrom-Json
if(!(Test-Path -LiteralPath $legacyPack.path)){throw 'Old app did not produce an actual committed pack'}
& $harness -Exe $CandidateExe -ExpectedSha256 $CandidateSha256 -OutDir $candidateRoot -Coat $Coat -Size $Size -MonitorSeconds $MonitorSeconds -SampleSeconds $SampleSeconds -BakeTimeoutSeconds $BakeTimeoutSeconds -OldCacheFrom $legacyPack.path
$compareArgs=@((Join-Path $PSScriptRoot 'compare-native.py'),'--legacy',$legacyRoot,'--candidate',$candidateRoot,'--output',(Join-Path $root 'comparison.json'),'--candidate-exe',$CandidateExe)
if($CandidateZip){$compareArgs+=@('--candidate-zip',$CandidateZip)}
if($RequirePerformanceGate){$compareArgs+='--require-gate'}
& python @compareArgs
exit $LASTEXITCODE
