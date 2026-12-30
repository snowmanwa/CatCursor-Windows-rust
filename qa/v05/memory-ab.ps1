[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$Baseline,[Parameter(Mandatory=$true)][string]$Candidate,[Parameter(Mandatory=$true)][string]$OutDir,[switch]$WarmBake,[int]$WarmTimeoutSeconds=900)
$ErrorActionPreference='Stop'
$Baseline=(Resolve-Path $Baseline).Path;$Candidate=(Resolve-Path $Candidate).Path
$out=[IO.Path]::GetFullPath($OutDir);if(Test-Path $out){throw "Output exists"};New-Item -ItemType Directory $out|Out-Null
$all=[Collections.Generic.List[object]]::new()
$summaries=[Collections.Generic.List[object]]::new()
$old=$env:LOCALAPPDATA
function Write-Preferences([string]$root,[bool]$baked){
 New-Item -ItemType Directory (Join-Path $root 'CatCursorPure') -Force|Out-Null
 @("black","78","1","fps=60","sounds=1","opacity=100","pointer=1",("baked="+[int]$baked),"updates=0","updates_schema=1","language=en","rate=60","autoquiet=0")|Set-Content -Encoding ascii (Join-Path $root 'CatCursorPure/preferences.txt')
}
function Get-GuardChildren($parent,[string]$exe){
 # The recovery guard is a direct child of this EXACT executable. Do not
 # enumerate processes by name, and never sample another independent instance.
 $result=@()
 $children=@(Get-CimInstance -ClassName Win32_Process -Filter ("ParentProcessId="+$parent.Id) -ErrorAction Stop)
 foreach($child in $children){
  if(!$child.ExecutablePath -or !$child.CommandLine){continue}
  if(![string]::Equals([IO.Path]::GetFullPath($child.ExecutablePath),$exe,[StringComparison]::OrdinalIgnoreCase)){continue}
  if($child.CommandLine -notmatch '(?i)(?:^|[\s"])--guard(?:[\s"]|$)'){continue}
  try{
   $cp=Get-Process -Id ([int]$child.ProcessId) -ErrorAction Stop
   if($cp.StartTime -lt $parent.StartTime){continue}
   if(![string]::Equals([IO.Path]::GetFullPath($cp.Path),$exe,[StringComparison]::OrdinalIgnoreCase)){continue}
   $result+=,$cp
  }catch{ # exited between CIM and process sample, no unrelated PID substitution
   continue
  }
 }
 return $result
}
function Warm-Prepare([string]$version,[string]$exe,[string]$appdata){
 $dir=Join-Path $out "$version-warm-prepare";New-Item -ItemType Directory $dir|Out-Null
 $env:LOCALAPPDATA=$appdata;Write-Preferences $appdata $true
 $p=Start-Process -FilePath $exe -WorkingDirectory $dir -PassThru
 $sw=[Diagnostics.Stopwatch]::StartNew()
 try{
  $ready=$null
  while($sw.Elapsed.TotalSeconds -lt $WarmTimeoutSeconds){
   $p.Refresh();if($p.HasExited){throw "$version prewarm exited $($p.ExitCode)"}
   $cacheDir=Join-Path $appdata 'CatCursorPure/frame-cache-v6'
   if(Test-Path $cacheDir){
    # The producer atomically renames a full valid v6 staging pack. Confirm
    # header/count and exact file identity; benchmark itself must report ready.
    foreach($file in @(Get-ChildItem -LiteralPath $cacheDir -File -Filter 'cat-0-*.ccrp')){
     $f=[IO.File]::OpenRead($file.FullName)
     try{$head=New-Object byte[] 24;$n=$f.Read($head,0,24)}finally{$f.Dispose()}
     if($n -eq 24 -and [Text.Encoding]::ASCII.GetString($head,0,8) -eq 'CCRP0006' -and [BitConverter]::ToUInt32($head,8) -eq 0 -and [BitConverter]::ToUInt32($head,20) -eq 1698){
      $ready=$file;break
     }
    }
   }
   if($ready){break};Start-Sleep -Milliseconds 1000
  }
  if(!$ready){throw "$version prewarm did not finish; no warmed-cache claim"}
  [ordered]@{seconds=$sw.Elapsed.TotalSeconds;name=$ready.Name;bytes=$ready.Length;sha256=(Get-FileHash $ready.FullName -Algorithm SHA256).Hash.ToLower()}|ConvertTo-Json|Set-Content -Encoding utf8 (Join-Path $dir 'prewarm.json')
 }finally{if(!$p.HasExited){Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue;try{$p.WaitForExit(3000)|Out-Null}catch{}}}
}
function Stats($rows,$field){
 $v=@($rows|ForEach-Object{[double]$_.$field}|Sort-Object)
 if(!$v.Count){return $null}
 $w=0.;$duration=[double]$rows[-1].seconds-[double]$rows[0].seconds
 for($i=1;$i -lt $rows.Count;$i++){$dt=[double]$rows[$i].seconds-[double]$rows[$i-1].seconds;$w+=$dt*([double]$rows[$i].$field+[double]$rows[$i-1].$field)/2}
 $p=($v.Count-1)*0.95;$j=[int][Math]::Floor($p);$p95=$v[$j]+($p-$j)*($v[[Math]::Min($j+1,$v.Count-1)]-$v[$j])
 [ordered]@{min=$v[0];mean=($v|Measure-Object -Average).Average;time_weighted_mean=if($duration -gt 0){$w/$duration}else{$null};p50=$v[[int][Math]::Floor(($v.Count-1)*0.5)];p95=$p95;max=$v[-1];last=$rows[-1].$field;span_seconds=$duration}
}
function CpuStats($rows){
 if($rows.Count -lt 2){return $null}
 $dt=[double]$rows[-1].seconds-[double]$rows[0].seconds
 $dcpu=[double]$rows[-1].cpu_s-[double]$rows[0].cpu_s
 # Child count changes make cumulative sum deltas unreliable; do not fake a CPU average.
 $guardCounts=@($rows|Select-Object -ExpandProperty guard_count -Unique)
 if($dt -le 0 -or $dcpu -lt 0 -or $guardCounts.Count -ne 1){return $null}
 [ordered]@{wall_s=$dt;cpu_delta_s=$dcpu;one_core_pct=100*$dcpu/$dt;whole_machine_pct=100*$dcpu/$dt/[Environment]::ProcessorCount}
}
function Measure-Run($version,$exe,$scenario,$arg,$seconds,$normal,$reuseAppdata=$null){
 $dir=Join-Path $out "$version-$scenario";New-Item -ItemType Directory $dir|Out-Null
 $env:LOCALAPPDATA=if($reuseAppdata){$reuseAppdata}else{Join-Path $dir 'appdata'}
 New-Item -ItemType Directory "$env:LOCALAPPDATA/CatCursorPure" -Force|Out-Null
 if($normal){
  # Explicitly keep system pointer, do not activate auto-start, updates or registry changes.
  Write-Preferences $env:LOCALAPPDATA $false
 }
 $sw=[Diagnostics.Stopwatch]::StartNew()
 $sp=@{FilePath=$exe;WorkingDirectory=$dir;PassThru=$true}
 if($arg){$sp.ArgumentList=$arg}
 $p=Start-Process @sp
 $r=[Collections.Generic.List[object]]::new()
 try{
  while($sw.Elapsed.TotalSeconds -lt $seconds){
   $p.Refresh()
   if($p.HasExited){break}
   $v=Get-Process -Id $p.Id -ErrorAction SilentlyContinue
   if($v){
    # Only normal run can own a guard. Benchmark mode never installs
    # a system cursor/guard. Enumeration failure must fail the scenario.
    $guards=if($normal){@(Get-GuardChildren $p $exe)}else{@()}
    $hp=0L;$hw=0L;$hc=0.;$ht=0;$hh=0;$hn=0
    foreach($g in $guards){try{$g.Refresh();if($g.HasExited){continue};$gp=$g.PrivateMemorySize64;$gw=$g.WorkingSet64;$gc=$g.TotalProcessorTime.TotalSeconds;$gt=$g.Threads.Count;$gh=$g.HandleCount;$hp+=$gp;$hw+=$gw;$hc+=$gc;$ht+=$gt;$hh+=$gh;$hn++}catch{}}
    $sample=[pscustomobject]@{version=$version;scenario=$scenario;seconds=[Math]::Round($sw.Elapsed.TotalSeconds,3);private_mib=[Math]::Round(($v.PrivateMemorySize64+$hp)/1MB,3);main_private_mib=[Math]::Round($v.PrivateMemorySize64/1MB,3);guard_private_mib=[Math]::Round($hp/1MB,3);guard_count=$hn;working_mib=[Math]::Round(($v.WorkingSet64+$hw)/1MB,3);cpu_s=[Math]::Round($v.TotalProcessorTime.TotalSeconds+$hc,4);threads=$v.Threads.Count+$ht;handles=$v.HandleCount+$hh}
    $r.Add($sample);$all.Add($sample)
   }
   Start-Sleep -Milliseconds 250
  }
  $p.Refresh()
  if(!$normal){
   if(!$p.HasExited){if(!$p.WaitForExit(5000)){throw "$version/$scenario timed out"}}
   if($p.ExitCode -ne 0){throw "$version/$scenario exit $($p.ExitCode)"}
   if(!(Test-Path "$dir/benchmark.txt")){throw "$version/$scenario missing benchmark output"}
  }elseif($p.HasExited){throw "$version/$scenario unexpectedly exited"}
 }finally{if(!$p.HasExited){Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue;try{$p.WaitForExit(3000)|Out-Null}catch{}}}
 if($r.Count -lt 3){throw "Not enough measurements $version/$scenario"}
 $r.ToArray()|Export-Csv "$dir/samples.csv" -NoTypeInformation
 $settled=@($r.ToArray()|Where-Object{$_.seconds -ge 2});if($settled.Count -eq 0){$settled=$r.ToArray()}
 $benchmark=if(Test-Path "$dir/benchmark.txt"){Get-Content "$dir/benchmark.txt" -Raw}else{$null}
 $sleep=@();$normalLate=@();$bakedState=$null
 if($scenario -eq 'idle'){
  if($benchmark -notmatch '(?m)^sleep_frames 0\s*$'){throw "$version sleep zero-render invariant not proven"}
  $sleep=@($r.ToArray()|Where-Object{$_.seconds -ge 10 -and $_.seconds -lt 17.5})
  if($sleep.Count -lt 3){throw "$version insufficient measured sleep samples"}
 }
 if($normal){$normalLate=@($r.ToArray()|Where-Object{$_.seconds -ge 20})}
 if($scenario -in @('baked-cold','baked-warm')){
  if($benchmark -notmatch '(?m)^baked_state\s+([0-3])\b'){throw "$version missing baked_state"}
  $bakedState=[int]$Matches[1]
  if($scenario -eq 'baked-warm' -and $bakedState -ne 2){throw "$version warm benchmark did not open a ready cache"}
 }
 $s=[ordered]@{version=$version;scenario=$scenario;samples=$r.Count;exe_sha256=(Get-FileHash $exe -Algorithm SHA256).Hash.ToLower();private_mib_all=(Stats ($r.ToArray()) 'private_mib');private_mib_after_start=(Stats $settled 'private_mib');working_mib_all=(Stats ($r.ToArray()) 'working_mib');private_mib_idle=(Stats $sleep 'private_mib');private_mib_normal_uncontrolled_late=(Stats $normalLate 'private_mib');main_private_mib_all=(Stats ($r.ToArray()) 'main_private_mib');guard_private_mib_all=(Stats ($r.ToArray()) 'guard_private_mib');guard_max_count=($r.ToArray()|Measure-Object -Property guard_count -Maximum).Maximum;baked_state=$bakedState;cpu_all=(CpuStats ($r.ToArray()));cpu_after_start=(CpuStats $settled);cpu_idle=(CpuStats $sleep);cpu_normal_uncontrolled_late=(CpuStats $normalLate);last_cpu_s=$r[-1].cpu_s;last_handles=$r[-1].handles;last_threads=$r[-1].threads;benchmark=$benchmark}
 $summaries.Add([pscustomobject]$s)
 $s|ConvertTo-Json -Depth 6|Tee-Object -FilePath "$dir/summary.json"
}
try{
 foreach($pair in @(@('v0.4.0',$Baseline),@('candidate',$Candidate))){
  Measure-Run $pair[0] $pair[1] 'active60' '--benchmark' 13 $false
  Measure-Run $pair[0] $pair[1] 'idle' '--benchmark-idle' 23 $false
  Measure-Run $pair[0] $pair[1] 'baked-cold' '--benchmark-baked' 13 $false
  Measure-Run $pair[0] $pair[1] 'normal' '' 60 $true
  if($WarmBake){
   $warmAppdata=Join-Path $out "$($pair[0])-warm-appdata"
   Warm-Prepare $pair[0] $pair[1] $warmAppdata
   Measure-Run $pair[0] $pair[1] 'baked-warm' '--benchmark-baked' 13 $false $warmAppdata
  }
 }
}finally{
 $env:LOCALAPPDATA=$old
 $all.ToArray()|Export-Csv "$out/all-samples.csv" -NoTypeInformation
 $summaries.ToArray()|ConvertTo-Json -Depth 7|Set-Content -Encoding utf8 "$out/summary.json"
}
$summary=$summaries.ToArray()
$summary|ForEach-Object{[pscustomobject]@{version=$_.version;scenario=$_.scenario;private_mean_mib=[Math]::Round($_.private_mib_after_start.mean,2);private_peak_mib=$_.private_mib_all.max;idle_mean_mib=if($_.private_mib_idle){[Math]::Round($_.private_mib_idle.mean,2)}else{$null};working_peak_mib=$_.working_mib_all.max}}|Format-Table -AutoSize

# User-facing thresholds are based on whole measured process private bytes,
# after startup, time-weighted over actual elapsed seconds. Not working set.
$compare=@()
foreach($cand in @($summary|Where-Object{$_.version -eq 'candidate'})){
 $base=@($summary|Where-Object{$_.version -eq 'v0.4.0' -and $_.scenario -eq $cand.scenario})
 if($base.Count -ne 1){continue};$base=$base[0]
 $bm=$base.private_mib_after_start.time_weighted_mean;$cm=$cand.private_mib_after_start.time_weighted_mean
 $bc=if($base.cpu_after_start){$base.cpu_after_start.one_core_pct}else{$null}
 $cc=if($cand.cpu_after_start){$cand.cpu_after_start.one_core_pct}else{$null}
 $compare += [pscustomobject]@{scenario=$cand.scenario;baseline_private_mean_mib=$bm;candidate_private_mean_mib=$cm;private_reduction_pct=if($bm -gt 0){100*($bm-$cm)/$bm}else{$null};meets_65_mib=($null -ne $cm -and $cm -le 65);meets_30_mib=($null -ne $cm -and $cm -le 30);baseline_cpu_onecore_pct=$bc;candidate_cpu_onecore_pct=$cc;cpu_not_higher=if($null -ne $bc -and $null -ne $cc){$cc -le $bc}else{$null};controlled_motion=($cand.scenario -ne 'normal');candidate_baked_state=$cand.baked_state}
}
$compare|ConvertTo-Json -Depth 5|Set-Content -Encoding utf8 (Join-Path $out 'comparison.json')
$compare|Format-Table -AutoSize
# Report failures, not silently certify or auto-release. Normal mode is uncontrolled;
# cold/warm bake and active/idle are separate rather than averaged together.
