[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$CandidateExe,[Parameter(Mandatory=$true)][string]$TrialExe,[Parameter(Mandatory=$true)][ValidatePattern("^[a-f0-9]{64}$")][string]$TrialSha,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'X64'){throw 'disposable native x64 runner required'}
$root=[IO.Path]::GetFullPath($OutDir)
if(Test-Path $root){throw 'fresh output required'}
New-Item -ItemType Directory $root|Out-Null
$candidate=(Resolve-Path -LiteralPath $CandidateExe).Path
$trial=(Resolve-Path -LiteralPath $TrialExe).Path
if((Get-FileHash $trial -Algorithm SHA256).Hash.ToLowerInvariant() -ne $TrialSha){throw 'exact DIB trial SHA mismatch'}
$candidateSha='58e9caad2d697146a72c93558237d8365482eb52bf9b932e02c51f171a1d35e2'
$oldSha='58f58cbf2038ca3f6b6b80d912a0538b0b70b2e89b9ee7d6a9b7cdd6df822ebc'
$old=Join-Path $root 'ChasePaw-v1.0.0-Windows-x64.exe'
curl.exe -fL --retry 3 'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-x64.exe' -o $old
if($LASTEXITCODE -ne 0 -or (Get-FileHash $old -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'original public executable SHA mismatch'}
if((Get-FileHash $candidate -Algorithm SHA256).Hash.ToLowerInvariant() -ne $candidateSha){throw 'exact candidate packaging artifact SHA mismatch'}
$harness=Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot '../v09/perf-app.ps1')
$from='      $f=[IO.File]::OpenRead($file.FullName)'
if(!$harness.Contains($from)){throw 'frozen pack finder changed'}
$harness=$harness.Replace($from,"      if(`$env:CHASEPAW_REQUIRE_INDEX -eq '1' -and !(Test-Path -LiteralPath ([IO.Path]::ChangeExtension(`$file.FullName,'.ccri')))){continue}`r`n"+$from)
$h=Join-Path $root 'seed-and-short-bench.ps1'
Set-Content -LiteralPath $h -Value $harness -Encoding utf8
Add-Type -Path (Join-Path $PSScriptRoot 'warm-long-driver.cs')
$plan=[ordered]@{frozen_source='8a7ebbd55082d1dd627bdc917dbf86eb40d0a99b';qa_commit=(git rev-parse HEAD).Trim();role='DIB trial three-version QA comparison only';trial_source='f02fb456fcdb69594ed6f04f665bcbc44fcd7cec';trial_sha=$TrialSha;baseline_sha=$oldSha;candidate_sha=$candidateSha;normal_groups=4;normal_measured_seconds_each=96;normal_prewarm_seconds_each=12;short_groups_before=1;short_groups_after=1;trajectory='60Hz 4s/3s lissajous, verify actual GetCursorPos, 12s repeating';settings='black/78/system pointer, sound/update/autoquiet disabled, baked=1, 60fps';physical_win11_tested=$false;original_short_failure_run=52963423835;original_short_failure_job=163982764839;no_outlier_exclusion=$true}
$plan|ConvertTo-Json -Depth 4|Set-Content (Join-Path $root 'plan.json')
Get-CimInstance Win32_OperatingSystem|Select Caption,Version,BuildNumber|ConvertTo-Json|Set-Content (Join-Path $root 'os.json')
Get-CimInstance Win32_Processor|Select Name,NumberOfCores,NumberOfLogicalProcessors|ConvertTo-Json|Set-Content (Join-Path $root 'cpu.json')
function Target([string]$who){
 if($who -eq 'baseline'){return @{exe=$old;sha=$oldSha;requireIndex='0'}}
 if($who -eq 'candidate'){return @{exe=$candidate;sha=$candidateSha;requireIndex='1'}}
 if($who -eq 'trial'){return @{exe=$trial;sha=$TrialSha;requireIndex='1'}}
 throw 'unknown version'
}
function Run-Short([string]$section){
 for($i=1;$i -le 1;$i++){
  $order=if($section -eq 'before'){@('baseline','candidate','trial')}else{@('trial','candidate','baseline')}
  foreach($who in $order){
   $t=Target $who;$env:CHASEPAW_REQUIRE_INDEX=$t.requireIndex
   $dir=Join-Path $root ("short-$section/pair-$i/$who")
   & pwsh -NoProfile -File $h -Exe $t.exe -ExpectedSha256 $t.sha -OutDir $dir -ControlledPhase baked-warm -Coat 0 -Size 78
   if($LASTEXITCODE -ne 0){throw "short original deterministic benchmark failed $section/$i/$who"}
   Start-Sleep -Seconds 2
  }
 }
}
# Supplemental, same deterministic benchmark as original failed run. Do not
# combine its totals with an earlier machine; separate workload/summary.
Run-Short 'before'
$seeds=@{}
foreach($who in @('baseline','candidate','trial')){
 $t=Target $who;$env:CHASEPAW_REQUIRE_INDEX=$t.requireIndex
 $dir=Join-Path $root "seed/$who"
 & pwsh -NoProfile -File $h -Exe $t.exe -ExpectedSha256 $t.sha -OutDir $dir -ControlledPhase warm-seed -Coat 0 -Size 78
 if($LASTEXITCODE -ne 0){throw "actual desktop cache seed failed: $who"}
 $pack=Get-Content -Raw (Join-Path $dir 'benchmark-warm-prepare/baked-pack.json')|ConvertFrom-Json
 $profile=Join-Path $dir 'benchmark-warm-appdata'
 $side=[IO.Path]::ChangeExtension($pack.path,'.ccri')
 if($who -ne 'baseline' -and !(Test-Path -LiteralPath $side)){throw 'warm candidate sidecar missing'}
 $seeds[$who]=@{profile=$profile;pack=$pack.path;pack_sha=$pack.sha256;pack_stamp=(Get-Item -LiteralPath $pack.path).LastWriteTimeUtc.Ticks;side=$side;side_sha=if(Test-Path $side){(Get-FileHash $side -Algorithm SHA256).Hash.ToLowerInvariant()}else{$null}}
}
if($seeds.baseline.pack_sha -ne $seeds.candidate.pack_sha -or $seeds.candidate.pack_sha -ne $seeds.trial.pack_sha){throw 'same-pack normal workload incompatible'}
$seeds|ConvertTo-Json -Depth 4|Set-Content (Join-Path $root 'seeds.json')
function Verify-Pack([string]$who){
 $seed=$seeds[$who]
 if(!(Test-Path -LiteralPath $seed.pack) -or (Get-FileHash $seed.pack -Algorithm SHA256).Hash.ToLowerInvariant() -ne $seed.pack_sha -or (Get-Item $seed.pack).LastWriteTimeUtc.Ticks -ne $seed.pack_stamp){throw 'committed warm pack changed or rebuilt'}
 if($seed.side_sha -and (!(Test-Path -LiteralPath $seed.side) -or (Get-FileHash $seed.side -Algorithm SHA256).Hash.ToLowerInvariant() -ne $seed.side_sha)){throw 'committed compact index changed or rebuilt'}
 $packs=@(Get-ChildItem (Split-Path $seed.pack) -Filter '*.ccrp' -File)
 if($packs.Count -ne 1){throw 'unexpected new bake target'}
}
$oldHome=$env:LOCALAPPDATA
for($i=1;$i -le 4;$i++){
 $order=switch($i){ 1 {@('baseline','candidate','trial')} 2 {@('trial','candidate','baseline')} 3 {@('candidate','trial','baseline')} 4 {@('baseline','trial','candidate')} }
 foreach($who in $order){
  $t=Target $who;Verify-Pack $who
  $dir=Join-Path $root "normal/pair-$i/$who"
  New-Item -Force -ItemType Directory $dir|Out-Null
  $seed=$seeds[$who];$env:LOCALAPPDATA=$seed.profile
  $prefs=Join-Path $seed.profile 'CatCursorPure/preferences.txt'
  # Re-establish exact documented normal-mode preferences on every owned launch.
  @('black','78','0','fps=60','sounds=0','opacity=100','pointer=1','baked=1','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0')|Set-Content -Encoding ascii -LiteralPath $prefs
  $other=@(Get-Process | Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'})
  if($other.Count -ne 0){throw 'unrelated or lingering pet process; refuse to compete'}
  $p=$null;$m=$null;$graceful=$false
  try{
   Write-Host "NORMAL WARM pair $i $who (12s motion warmup, 96s effective)"
   $p=Start-Process -FilePath $t.exe -WorkingDirectory $dir -PassThru
   $m=[ChasePawWarmLong]::Measure($p,$t.exe,12,96,(Join-Path $dir 'samples.csv'))
   if(!$m.CursorRestored){throw 'test pointer restoration failed'}
   Verify-Pack $who
   $graceful=[ChasePawWarmLong]::CloseOwned($p,$t.exe)
   if(!$graceful){throw 'owned native close failed'}
   $m.OwnedProcessClosed=$true
   $motion=[ordered]@{}
   foreach($field in $m.GetType().GetFields()){ $motion[$field.Name]=$field.GetValue($m) }
   [ordered]@{version=$who;pair=$i;order=$order;binary_sha=$t.sha;pack_sha=$seed.pack_sha;side_sha=$seed.side_sha;motion=$motion;cpu_one_core_pct=(100*$m.CpuSeconds/$m.EffectiveSeconds);scope='normal-mode deterministic actual cursor motion; observed layered HWND position changes are not app internal FPS';physical_win11_tested=$false}|ConvertTo-Json -Depth 5|Set-Content (Join-Path $dir 'result.json')
   Get-Content (Join-Path $dir 'result.json')
  }finally{
   if($p -and !$p.HasExited){
    # Only our owned launched child; no global process termination.
    try{[void][ChasePawWarmLong]::CloseOwned($p,$t.exe)}catch{}
    if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}
   }
   $env:LOCALAPPDATA=$oldHome
  }
  Start-Sleep -Seconds 2
 }
}
Run-Short 'after'
python (Join-Path $PSScriptRoot 'analyze-warm-trial.py') --root $root
if($LASTEXITCODE -ne 0){throw 'DIB trial comparison did not achieve measured goal or incomplete; preserve all raw evidence'}
