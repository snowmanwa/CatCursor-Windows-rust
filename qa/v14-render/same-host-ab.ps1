[CmdletBinding()]
param([Parameter(Mandatory)][string]$Baseline,[Parameter(Mandatory)][string]$Candidate,[Parameter(Mandatory)][string]$CandidateSha,[Parameter(Mandatory)][string]$SeedCache,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'X64'){throw 'disposable native x64 host required'}
$base=(Resolve-Path -LiteralPath $Baseline).Path;$cand=(Resolve-Path -LiteralPath $Candidate).Path;$seed=(Resolve-Path -LiteralPath $SeedCache).Path
$baseSha='9704f8870d34f4cd6d8ea6c20d811417ed08230248c859a66bb07e2c327341fe';$seedSha='833a27e6be5e7fa0a3264a90d0f23c7e907a9cddc7d9e7b6480e0458aa95c810'
if((Get-FileHash $base).Hash.ToLowerInvariant() -ne $baseSha -or (Get-FileHash $cand).Hash.ToLowerInvariant() -ne $CandidateSha -or (Get-FileHash $seed).Hash.ToLowerInvariant() -ne $seedSha -or (Get-Item $seed).Length -ne 28820844){throw 'exact EXE or warm seed hash/size mismatch'}
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'fresh QA output required'};New-Item -ItemType Directory $root|Out-Null
$oldHome=$env:LOCALAPPDATA
$driver=Join-Path (Get-Location) 'qa/v101/warm-long-driver.cs'
$body=Get-Content -Raw -LiteralPath $driver
$duration='warmSeconds==12&&(measureSeconds==120||measureSeconds==96)'
if(!$body.Contains($duration)){throw 'prior hosted real-motion driver's predeclared duration guard changed'}
$body=$body.Replace($duration,'warmSeconds==12&&measureSeconds==36')
Add-Type -TypeDefinition $body
Add-Type -TypeDefinition @'
using System;using System.Diagnostics;using System.Runtime.InteropServices;
public static class CPPerfClock {
 [DllImport("kernel32.dll",SetLastError=true)]static extern bool GetProcessTimes(IntPtr h,out long c,out long e,out long k,out long u);
 public static double Cpu(IntPtr h){long c,e,k,u;if(!GetProcessTimes(h,out c,out e,out k,out u))throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());return (k+u)/10000000.0;}
}
'@
$variants=@{baseline=@{exe=$base;sha=$baseSha;source='64373b1ba99581bf34964a45234b0db642bc57a2'};candidate=@{exe=$cand;sha=$CandidateSha;source='6c07e7a409ee0e0f8ef413ecee899b2f26d736dd'}}
$records=[Collections.Generic.List[object]]::new()
function Row($r){$records.Add($r);Write-Host ('SCHEDULER_AB '+($r|ConvertTo-Json -Depth 10 -Compress))}
function No-Other{
 if(@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'}).Count -gt 0){throw 'unrelated or lingering pet process; do not interfere'}
}
function Bench([string]$who,[string]$flag,[string]$label,[int]$pair){
 No-Other;$exe=$variants[$who].exe;$dir=Join-Path $root "benchmark/$label/$pair/$who";New-Item -ItemType Directory $dir -Force|Out-Null
 $profile=Join-Path $dir 'appdata';New-Item -ItemType Directory $profile|Out-Null;$env:LOCALAPPDATA=$profile
 $p=$null
 try{
  $timer=[Diagnostics.Stopwatch]::StartNew();$p=Start-Process -FilePath $exe -ArgumentList @($flag) -WorkingDirectory $dir -PassThru
  $h=$p.Handle;$memory=[Collections.Generic.List[double]]::new()
  while(!$p.HasExited){$p.Refresh();if(!$p.HasExited){try{$memory.Add($p.PrivateMemorySize64/1MB)}catch{if(!$p.HasExited){throw}}};Start-Sleep -Milliseconds 300;if($timer.Elapsed.TotalSeconds -gt 95){throw "benchmark timeout $label $who"}}
  if($p.ExitCode -ne 0 -or !(Test-Path (Join-Path $dir 'benchmark.txt'))){throw "actual native benchmark failed $label $who exit $($p.ExitCode)"}
  $cpu=[CPPerfClock]::Cpu($h);$raw=Get-Content -Raw (Join-Path $dir 'benchmark.txt')
  $r=[regex]::Match($raw,'(?m)^seconds ([0-9.]+) frames (\d+) fps ([0-9.]+)')
  if(!$r.Success){throw 'missing actual benchmark frame counters'}
  $seconds=[double]::Parse($r.Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)
  $row=[ordered]@{kind='benchmark';mode=$label;pair=$pair;build=$who;sha256=$variants[$who].sha;source=$variants[$who].source;seconds=$seconds;frames=[int]$r.Groups[2].Value;fps=[double]::Parse($r.Groups[3].Value,[Globalization.CultureInfo]::InvariantCulture);app_cpu_single_core_pct=100*$cpu/$seconds;private_sample_peak_mib=($memory|Measure-Object -Maximum).Maximum;private_sample_avg_mib=($memory|Measure-Object -Average).Average;full_output=$raw}
  $row|ConvertTo-Json -Depth 5|Set-Content (Join-Path $dir 'result.json');Row $row
 }finally{
  if($p -and !$p.HasExited){try{[void][ChasePawWarmLong]::CloseOwned($p,$exe)}catch{};if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}}
  $env:LOCALAPPDATA=$oldHome
 }
}
$ns='frame-cache-v9-ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
$cacheName='cat-0-3fd8f5c28f5c28f6.ccrp'
$profiles=@{}
foreach($who in ('baseline','candidate')){
 $profile=Join-Path $root "warm-$who-appdata";$parent=Join-Path $profile 'CatCursorPure'
 $folder=Join-Path $parent $ns;New-Item -ItemType Directory $folder -Force|Out-Null
 $dst=Join-Path $folder $cacheName;Copy-Item -LiteralPath $seed -Destination $dst
 $profiles[$who]=@{path=$profile;prefs=(Join-Path $parent 'preferences.txt');pack=$dst;ticks=(Get-Item -LiteralPath $dst).LastWriteTimeUtc.Ticks;folder=$folder}
}
function Verify-Warm([string]$who){
 $q=$profiles[$who]
 if(!(Test-Path -LiteralPath $q.pack -PathType Leaf) -or (Get-FileHash -LiteralPath $q.pack).Hash.ToLowerInvariant() -ne $seedSha -or (Get-Item -LiteralPath $q.pack).LastWriteTimeUtc.Ticks -ne $q.ticks -or @(Get-ChildItem -LiteralPath $q.folder -File -Filter '*.ccrp').Count -ne 1){throw 'reused exact warm pack changed/rebaked/missing'}
}
function Actual-Normal([string]$who,[int]$pair,[string[]]$order){
 No-Other;Verify-Warm $who;$q=$profiles[$who];$exe=$variants[$who].exe
 $dir=Join-Path $root "normal-auto/$pair/$who";New-Item -ItemType Directory $dir -Force|Out-Null
 @('black','78','0','fps=60','sounds=0','opacity=100','pointer=1','chasepaw_cursor_theme=0','baked=1','updates=0','updates_schema=1','language=en','rate=auto','autoquiet=0','enhanced_interaction=0')|Set-Content -Encoding ascii -LiteralPath $q.prefs
 $profileSha=(Get-FileHash -LiteralPath $q.prefs).Hash.ToLowerInvariant()
 $env:LOCALAPPDATA=$q.path;$p=$null
 try{
  $p=Start-Process -FilePath $exe -WorkingDirectory $dir -PassThru
  $m=[ChasePawWarmLong]::Measure($p,$exe,12,36,(Join-Path $dir 'samples.csv'))
  if(!$m.CursorRestored){throw 'disposable hosted cursor not restored'}
  Verify-Warm $who
  if(![ChasePawWarmLong]::CloseOwned($p,$exe)){throw 'owned normal app not gracefully closed'}
  $m.OwnedProcessClosed=$true
  $motion=[ordered]@{};foreach($field in $m.GetType().GetFields()){$motion[$field.Name]=$field.GetValue($m)}
  $r=[ordered]@{kind='normal-auto';pair=$pair;order=$order;build=$who;sha256=$variants[$who].sha;source=$variants[$who].source;pack_sha256=$seedSha;prefs_initial_sha256=$profileSha;motion=$motion;cpu_one_core_pct=(100*$m.CpuSeconds/$m.EffectiveSeconds);scope='ordinary native app (no benchmark flag) Auto mode; real 60Hz cursor trajectory and observed layered HWND position changes proxy, not internal FPS';physical_win11_tested=$false}
  $r|ConvertTo-Json -Depth 8|Set-Content (Join-Path $dir 'result.json');Row $r
 }finally{
  if($p -and !$p.HasExited){try{[void][ChasePawWarmLong]::CloseOwned($p,$exe)}catch{};if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}}
  $env:LOCALAPPDATA=$oldHome
 }
}
try{
 Row @{kind='host';os=(Get-CimInstance Win32_OperatingSystem|Select-Object Caption,Version);cpu=@(Get-CimInstance Win32_Processor|Select-Object Name,NumberOfCores,NumberOfLogicalProcessors);profile='black 78 System pointer Auto, sounds/theme/updates/quiet/enhanced OFF, prior exact warm cache; same-host 2 reversed-order pairs; 12s warmup 36s movement';seed_sha=$seedSha;source=$variants.candidate.source}
 foreach($entry in @(@{flag='--benchmark';label='fixed60'},@{flag='--benchmark-fps30';label='fixed30'},@{flag='--benchmark-auto';label='auto'})){
  for($pair=1;$pair -le 2;$pair++){
   $order=if($pair%2 -eq 1){@('baseline','candidate')}else{@('candidate','baseline')}
   foreach($who in $order){Bench $who $entry.flag $entry.label $pair;Start-Sleep -Seconds 1}
  }
 }
 # One explicit legacy rest/long-sleep witness per build. The integrated
 # reviewer separately owns the full behavior/asset regression suite.
 foreach($who in ('candidate','baseline')){Bench $who '--benchmark-idle' 'idle' 1;Start-Sleep -Seconds 1}
 foreach($who in ('baseline','candidate')){Bench $who '--benchmark-sleep' 'sleep' 1;Start-Sleep -Seconds 1}
 for($pair=1;$pair -le 2;$pair++){
  $order=if($pair%2 -eq 1){@('baseline','candidate')}else{@('candidate','baseline')}
  foreach($who in $order){Actual-Normal $who $pair $order;Start-Sleep -Seconds 2}
 }
 No-Other
 Row @{kind='complete';all_runs_observed=$true;asset_pack_unchanged=$true;physical_windows_tested=$false}
}finally{
 $env:LOCALAPPDATA=$oldHome;$records|ConvertTo-Json -Depth 8|Set-Content (Join-Path $root 'all-results.json')
}
