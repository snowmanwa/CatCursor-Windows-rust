[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$CandidateExe,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
$oldPin='58f58cbf2038ca3f6b6b80d912a0538b0b70b2e89b9ee7d6a9b7cdd6df822ebc'
if([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'X64'){throw 'same-machine performance gate uses native x64'}
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'disposable hosted runner required'}
$CandidateExe=(Resolve-Path -LiteralPath $CandidateExe).Path
if((Get-Item -LiteralPath $CandidateExe).VersionInfo.ProductVersion -ne '1.0.1'){throw 'not v1.0.1 actual native candidate'}
$nowPin=(Get-FileHash -LiteralPath $CandidateExe -Algorithm SHA256).Hash.ToLowerInvariant()
if($nowPin -eq $oldPin){throw 'candidate not distinct from published baseline'}
$root=[IO.Path]::GetFullPath($OutDir)
if(Test-Path $root){throw 'fresh evidence directory required'}
New-Item -ItemType Directory $root|Out-Null
$old=Join-Path $root 'ChasePaw-v1.0.0-Windows-x64.exe'
curl.exe -fL --retry 3 'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-x64.exe' -o $old
if($LASTEXITCODE -ne 0 -or (Get-FileHash $old -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldPin){throw 'published v1.0.0 executable identity mismatch'}
# Reuse the proven process sampler, isolated profiles, ownership checks and
# actual production app benchmark arguments. Add only a wake selector and
# candidate sidecar readiness gate, preserving all historical sampler math.
$harness=Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot '../v09/perf-app.ps1')
$before="[ValidateSet('all','active60','idle','baked-warm','warm-seed','normal-cold')]"
if(!$harness.Contains($before)){throw 'historical harness selector drift'}
$harness=$harness.Replace($before,"[ValidateSet('all','active60','idle','baked-warm','warm-seed','normal-cold','sleep-wake')]")
# Select the wake test directly without adding the cold condition to wake mode.
$from="    Benchmark 'sleep-wake' '--benchmark-sleep' (Join-Path `$out 'sleep-appdata') 68 `$false"
if(!$harness.Contains($from)){throw 'historic sleep benchmark call missing'}
$harness=$harness.Replace($from, "    if(`$ControlledPhase -eq 'all'){"+$from+"}")
$from="  if(`$ControlledPhase -in @('all','idle')){Benchmark 'idle' '--benchmark-idle' (Join-Path `$out 'idle-appdata') 23 `$false}"
if(!$harness.Contains($from)){throw 'historic idle benchmark call missing'}
$harness=$harness.Replace($from,$from+"`r`n  if(`$ControlledPhase -eq 'sleep-wake'){Benchmark 'sleep-wake' '--benchmark-sleep' (Join-Path `$out 'sleep-appdata') 68 `$false}")
$from='      $f=[IO.File]::OpenRead($file.FullName)'
if(!$harness.Contains($from)){throw 'historic pack finder missing'}
$harness=$harness.Replace($from,"      if(`$env:CHASEPAW_REQUIRE_INDEX -eq '1' -and !(Test-Path -LiteralPath ([IO.Path]::ChangeExtension(`$file.FullName,'.ccri')))){continue}`r`n"+$from)
$h=Join-Path $root 'isolated-perf-app.ps1';Set-Content -Encoding utf8 -LiteralPath $h $harness
$plan=[Collections.Generic.List[object]]::new()
$phases=@('active60','idle','baked-warm','normal-cold')
for($i=1;$i -le 4;$i++){
 for($j=0;$j -lt 4;$j++){
  $phase=$phases[(($i-1)+$j)%4]
  $order=if($i%2 -eq 1){@('baseline','candidate')}else{@('candidate','baseline')}
  $plan.Add([ordered]@{phase=$phase;pair=$i;order=$order;folder=("{0}/pair-{1:d2}" -f $phase,$i)})
 }
}
for($i=1;$i -le 2;$i++){
 $order=if($i -eq 1){@('baseline','candidate')}else{@('candidate','baseline')}
 $plan.Add([ordered]@{phase='sleep-wake';pair=$i;order=$order;folder=('sleep-wake/pair-{0:d2}' -f $i)})
}
$planPath=Join-Path $root 'plan.json'
[ordered]@{source_commit=(git rev-parse HEAD).Trim();baseline_sha=$oldPin;candidate_sha=$nowPin;baseline_version='1.0.0';candidate_version='1.0.1';same_machine=$true;plan=$plan.ToArray();no_outlier_exclusion=$true;physical_win11_tested=$false}|ConvertTo-Json -Depth 6|Set-Content $planPath
foreach($row in $plan){
 foreach($who in $row.order){
  $isOld=$who -eq 'baseline'
  $env:CHASEPAW_REQUIRE_INDEX=if($isOld){'0'}else{'1'}
  $exe=if($isOld){$old}else{$CandidateExe};$pin=if($isOld){$oldPin}else{$nowPin}
  $dir=Join-Path $root ($row.folder+'/'+$who)
  $coat=if($row.phase -eq 'normal-cold'){14}else{0};$size=if($row.phase -eq 'normal-cold'){55}else{78}
  Write-Host "QA $who $($row.phase) pair $($row.pair)"
  & pwsh -NoProfile -File $h -Exe $exe -ExpectedSha256 $pin -OutDir $dir -Coat $coat -Size $size -ControlledPhase $row.phase -MonitorSeconds 10
  if($LASTEXITCODE -ne 0){throw "actual paired test failed: $who $($row.phase) $($row.pair)"}
  Start-Sleep -Seconds 2
 }
}
python (Join-Path $PSScriptRoot 'analyze-perf.py') --root $root
if($LASTEXITCODE -ne 0){throw 'paired measured performance gate failed; inspect full evidence'}
