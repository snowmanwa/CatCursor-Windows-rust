[CmdletBinding()]
param(
 [Parameter(Mandatory=$true)][string]$LegacyExe,
 [Parameter(Mandatory=$true)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$LegacySha256,
 [Parameter(Mandatory=$true)][string]$CandidateExe,
 [Parameter(Mandatory=$true)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$CandidateSha256,
 [Parameter(Mandatory=$true)][string]$OutDir,
 [ValidateRange(16,20)][int]$Pairs=18,
 [ValidateRange(2,8)][int]$ColdPairs=4,
 [switch]$SamePackV090,
 [switch]$Short
)
# Same-runner aggregate CPU experiment; original compare-native and per-pair
# repeat-warm gates remain separate and are not overridden by this report.
# No instrumentation, no exclusion/early stop based on performance results.
$ErrorActionPreference='Stop'
$runPairs=if($Short){2}else{$Pairs}
$runColdPairs=if($Short){2}else{$ColdPairs}
if(($runPairs%2) -or ($runColdPairs%2)){throw 'Use even AB/BA pair counts'}
$baselineKind=if($SamePackV090){'v090-samepack'}else{'v081-historical'}
$expectedBaseline=if($SamePackV090){'583fcce6b989572e03d1e06f0de8b5dd80acd4396f616d3f0fdd27aac72295ca'}else{'7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e'}
if($LegacySha256.ToLowerInvariant() -ne $expectedBaseline){throw 'Exact published baseline EXE SHA required'}
if($LegacySha256 -eq $CandidateSha256){throw 'Distinct executable identities required'}
$LegacyExe=(Resolve-Path -LiteralPath $LegacyExe).Path
$CandidateExe=(Resolve-Path -LiteralPath $CandidateExe).Path
foreach($version in @(@{exe=$LegacyExe;sha=$LegacySha256},@{exe=$CandidateExe;sha=$CandidateSha256})){
 if((Get-FileHash -LiteralPath $version.exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne $version.sha.ToLowerInvariant()){throw 'Executable hash mismatch'}
}
$root=[IO.Path]::GetFullPath($OutDir)
if(Test-Path -LiteralPath $root){throw 'A fresh experiment output directory is required'}
New-Item -ItemType Directory -Path $root|Out-Null
$harness=Join-Path $PSScriptRoot '../v09/perf-app.ps1'
$analyzer=Join-Path $PSScriptRoot 'sustained-analyze.py'
$phases=@('active60','idle','baked-warm')
$plan=[Collections.Generic.List[object]]::new()
for($i=1;$i -le $runPairs;$i++){
 # Rotate modes by round to balance the machine's time drift.
 for($j=0;$j -lt 3;$j++){
  $phase=$phases[(($i-1)+$j)%3]
  $order=if($i%2 -eq 1){@('legacy','candidate')}else{@('candidate','legacy')}
  $plan.Add([ordered]@{phase=$phase;pair=$i;order=@($order);dir=('{0}/pair-{1:d2}' -f $phase,$i)})
 }
}
for($i=1;$i -le $runColdPairs;$i++){
 $order=if($i%2 -eq 1){@('legacy','candidate')}else{@('candidate','legacy')}
 $plan.Add([ordered]@{phase='normal-cold';pair=$i;order=@($order);dir=('normal-cold/pair-{0:d2}' -f $i)})
}
[ordered]@{
 schema='ccr-sustained-native-v2';baselineKind=$baselineKind;shortOnly=[bool]$Short;legacyExeSha=$LegacySha256.ToLowerInvariant();candidateExeSha=$CandidateSha256.ToLowerInvariant()
 pairsPerCpuMode=$runPairs;coldPairs=$runColdPairs;minimumSampledWallSecondsPerVersion=if($Short){14}else{120}
 scope='same Windows runner, exact published baseline and actual default-feature candidate, black/78 controlled benchmarks; longhair/55 actual fresh cold bake'; officialPackSha256='ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
 noOutlierExclusion=$true;plan=@($plan.ToArray())
}|ConvertTo-Json -Depth 6|Set-Content -LiteralPath (Join-Path $root 'plan.json') -Encoding utf8
function Invoke-Run([string]$which,[string]$phase,[string]$out,$seed){
 $isLegacy=$which -eq 'legacy'
 $exe=if($isLegacy){$LegacyExe}else{$CandidateExe}
 $sha=if($isLegacy){$LegacySha256}else{$CandidateSha256}
 $coat=if($phase -eq 'normal-cold'){14}else{0}
 $size=if($phase -eq 'normal-cold'){55}else{78}
 $params=@{Exe=$exe;ExpectedSha256=$sha;OutDir=$out;Coat=$coat;Size=$size;ControlledPhase=$phase;LegacyV081=($isLegacy -and !$SamePackV090)}
 if($seed){$params['WarmSeedPath']=$seed.path;$params['WarmSeedSha256']=$seed.sha256}
 & $harness @params
}
# Seed preparation is predeclared setup, NOT a measured warm run; there is
# no benchmark in the warm-seed phase. Each fresh test copies only its own
# executable's actual validated committed pack.
$seeds=@{}
New-Item -ItemType Directory -Path (Join-Path $root 'seeds')|Out-Null
foreach($which in @('legacy','candidate')){
 $seedDir=Join-Path $root "seeds/$which"
 Invoke-Run $which 'warm-seed' $seedDir $null
 $pack=Get-Content -LiteralPath (Join-Path $seedDir 'benchmark-warm-prepare/baked-pack.json') -Raw|ConvertFrom-Json
 if(!$pack -or !(Test-Path -LiteralPath $pack.path)){throw 'Warm seed missing'}
 $seeds[$which]=[ordered]@{path=$pack.path;sha256=$pack.sha256;scale=$pack.scale;name=$pack.name;count=$pack.count;ticks=(Get-Item -LiteralPath $pack.path).LastWriteTimeUtc.Ticks.ToString([Globalization.CultureInfo]::InvariantCulture)}
}
if($seeds.legacy.name -ne $seeds.candidate.name -or $seeds.legacy.scale -ne $seeds.candidate.scale -or $seeds.legacy.count -ne $seeds.candidate.count){throw 'Warm seed target differs across executables'}
if($SamePackV090 -and $seeds.legacy.sha256 -ne $seeds.candidate.sha256){throw 'Same-pack warm gate requires identical committed seed bytes; investigate exact cache before comparison'}
$seeds|ConvertTo-Json -Depth 4|Set-Content -LiteralPath (Join-Path $root 'seeds.json') -Encoding utf8
foreach($entry in $plan){
 $pairDir=Join-Path $root $entry.dir
 New-Item -ItemType Directory -Path $pairDir -Force|Out-Null
 Write-Host ("Sustained {0} pair {1} order {2}" -f $entry.phase,$entry.pair,($entry.order -join ','))
 foreach($which in $entry.order){
  $seed=if($entry.phase -eq 'baked-warm'){$seeds[$which]}else{$null}
  Invoke-Run $which $entry.phase (Join-Path $pairDir $which) $seed
  Start-Sleep -Seconds 2
 }
}
# Verify original immutable seed files survived the whole experiment.
$integrity=@{}
foreach($which in @('legacy','candidate')){
 $s=$seeds[$which]
 $hash=(Get-FileHash -LiteralPath $s.path -Algorithm SHA256).Hash.ToLowerInvariant()
 $ticks=(Get-Item -LiteralPath $s.path).LastWriteTimeUtc.Ticks
 $same=($hash -eq $s.sha256 -and $ticks -eq [long]$s.ticks)
 $integrity[$which]=[ordered]@{sha256=$hash;expectedSha256=$s.sha256;ticks=[string]$ticks;expectedTicks=[string]$s.ticks;unchanged=$same}
}
$integrity|ConvertTo-Json -Depth 3|Set-Content -LiteralPath (Join-Path $root 'seed-integrity.json') -Encoding utf8
if(!$integrity.legacy.unchanged -or !$integrity.candidate.unchanged){throw 'Original warm seed changed'}
& python $analyzer --root $root
if($LASTEXITCODE -ne 0){throw "Sustained aggregate gate failed; raw data retained under $root"}
