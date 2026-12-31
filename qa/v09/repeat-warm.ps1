[CmdletBinding()]
param([Parameter(Mandatory)][string]$LegacyExe,[Parameter(Mandatory)][string]$LegacySha256,[Parameter(Mandatory)][string]$CandidateExe,[Parameter(Mandatory)][string]$CandidateSha256,[Parameter(Mandatory)][string]$OutDir,[ValidateRange(1,10)][int]$Pairs=3,[switch]$Diagnostic)
$ErrorActionPreference='Stop'
$LegacyExe=(Resolve-Path -LiteralPath $LegacyExe).Path;$CandidateExe=(Resolve-Path -LiteralPath $CandidateExe).Path
if(!$Diagnostic -and $LegacySha256.ToLowerInvariant() -ne '7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e'){throw 'Strict repeats require published v0.8.1 SHA'}
if($LegacySha256 -eq $CandidateSha256){throw 'Distinct executable hashes required'}
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path -LiteralPath $root){throw 'Fresh output required'};New-Item -ItemType Directory -Path $root|Out-Null
$harness=Join-Path $PSScriptRoot 'perf-app.ps1';$rows=[Collections.Generic.List[object]]::new()
for($i=1;$i -le $Pairs;$i++){
 $order=if($i%2 -eq 1){@('legacy','candidate')}else{@('candidate','legacy')};$results=@{};$round=Join-Path $root "pair-$i";New-Item -ItemType Directory -Path $round|Out-Null
 foreach($which in $order){$legacy=$which -eq 'legacy';$exe=if($legacy){$LegacyExe}else{$CandidateExe};$sha=if($legacy){$LegacySha256}else{$CandidateSha256};$out=Join-Path $round $which
  & $harness -Exe $exe -ExpectedSha256 $sha -OutDir $out -Coat 0 -Size 78 -SampleSeconds 1 -ControlledWarmOnly -LegacyV081:$legacy
  $r=Get-Content -LiteralPath (Join-Path $out 'baked-warm/summary.json') -Raw|ConvertFrom-Json
  if($r.metadata.actual_baked_state -ne 2 -or $r.metadata.benchmark_text -notmatch '\bfps ([0-9.]+)'){throw 'Missing ready bake/FPS evidence'}
  $fps=[double]::Parse($Matches[1],[Globalization.CultureInfo]::InvariantCulture)
  $stable=Get-Content -LiteralPath (Join-Path $out 'benchmark-warm-prepare/warm-cache-unchanged.json') -Raw|ConvertFrom-Json
  if(!$stable.unchanged -or $stable.expectedSha256 -ne $stable.sha256 -or $stable.expectedTicks -ne $stable.actualTicks){throw 'Warm cache identity evidence failed'}
  if($Diagnostic -and $r.metadata.benchmark_text -notmatch '(?m)^probe (cache\.frame|motion\.tick\.inclusive) '){throw 'Diagnostic binary has no expected counters'}
  if(!$Diagnostic -and $r.metadata.benchmark_text -match '(?m)^probe '){throw 'Instrumented binary not valid for strict timing'}
  $results[$which]=[ordered]@{cpu_one_core_pct=$r.cpu_one_core_pct;fps=$fps;private_mib=$r.private_mib.time_weighted_mean;samples=$r.samples;wall_s=$r.sampled_wall_seconds;source_sha=$r.exe_sha256;warmCacheVerified=$stable.unchanged}
  Start-Sleep -Seconds 3
 }
 $a=$results.legacy;$b=$results.candidate;$pass=($b.cpu_one_core_pct -le $a.cpu_one_core_pct -and $a.fps -ge 58 -and $b.fps -ge 58 -and $b.private_mib -le 25)
 $row=[ordered]@{pair=$i;order=($order -join ',');legacy=$a;candidate=$b;cpu_delta_pct_points=($b.cpu_one_core_pct-$a.cpu_one_core_pct);strict_pair_pass=if($Diagnostic){$null}else{$pass}}
 $rows.Add($row);ConvertTo-Json -InputObject $rows.ToArray() -Depth 6|Set-Content -LiteralPath (Join-Path $root 'repeats.json')
 Write-Host ($row|ConvertTo-Json -Depth 6 -Compress)
}
if(!$Diagnostic -and @($rows.ToArray()|Where-Object {!$_.strict_pair_pass}).Count -gt 0){throw 'At least one strict paired warm CPU/FPS/private-memory repetition failed; inspect all raw summaries'}
