[CmdletBinding()]
param(
 [Parameter(Mandatory=$true)][string]$Baseline,
 [Parameter(Mandatory=$true)][string]$Candidate,
 [Parameter(Mandatory=$true)][string]$OutDir,
 [int]$ColdTimeoutSeconds=1200,
 [int]$WarmSeconds=90,
 [ValidateSet(55,78)][int]$Size=55,
 [string[]]$MonitorPoint=@(),
 [switch]$OneMonitor
)
# Requires instrumented identical QA entry points in all three source builds.
# Does not move the physical cursor, change display DPI, use an installed appdata,
# activate the system cursor, or start normal UI automation.
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
if($WarmSeconds -lt 90){throw 'Warm steady measurement must be at least 90 seconds'}
if($ColdTimeoutSeconds -lt 90){throw 'Cold timeout is too short for an honest full pack'}
$root=[IO.Path]::GetFullPath($OutDir)
if(Test-Path -LiteralPath $root){throw "Use exclusive new output directory: $root"}
New-Item -ItemType Directory $root|Out-Null
$versions=@([pscustomobject]@{Name='v0.4-trace';Exe=(Resolve-Path -LiteralPath $Baseline).Path},[pscustomobject]@{Name='E-trace';Exe=(Resolve-Path -LiteralPath $Candidate).Path})

$versions|ForEach-Object{[ordered]@{version=$_.Name;exe=$_.Exe;sha256=(Get-FileHash $_.Exe -Algorithm SHA256).Hash.ToLowerInvariant()}}|ConvertTo-Json -Depth 3|Set-Content -Encoding utf8 (Join-Path $root 'binaries.json')

# Enumerate real monitors. Probe logs the app's own effective DPI/scale and is
# authoritative; this function merely chooses valid physical monitor centres.
if($MonitorPoint.Count -eq 0){
 Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class SmallBakeMonitor {
 [StructLayout(LayoutKind.Sequential)] public struct RECT {public int L,T,R,B;}
 [StructLayout(LayoutKind.Sequential)] public struct INFO {public int cbSize;public RECT monitor;public RECT work;public uint flags;}
 public class Row {public int x,y,dpiX,dpiY;public bool dpiKnown,primary;}
 private delegate bool Callback(IntPtr h,IntPtr dc,ref RECT r,IntPtr ctx);
 [DllImport("user32.dll")] private static extern bool EnumDisplayMonitors(IntPtr dc,IntPtr clip,Callback cb,IntPtr data);
 [DllImport("user32.dll",CharSet=CharSet.Auto)] private static extern bool GetMonitorInfo(IntPtr h,ref INFO info);
 [DllImport("user32.dll")] private static extern IntPtr SetThreadDpiAwarenessContext(IntPtr ctx);
 [DllImport("shcore.dll")] private static extern int GetDpiForMonitor(IntPtr h,int kind,out uint x,out uint y);
 public static Row[] Read(){
  List<Row> list=new List<Row>();IntPtr old=IntPtr.Zero;
  try{old=SetThreadDpiAwarenessContext(new IntPtr(-4));}catch(EntryPointNotFoundException){}
  try{
   Callback cb=delegate(IntPtr h,IntPtr dc,ref RECT r,IntPtr ctx){
    INFO i=new INFO();i.cbSize=Marshal.SizeOf(typeof(INFO));if(!GetMonitorInfo(h,ref i))return true;
    uint dx=0,dy=0;bool known=false;
    try{known=GetDpiForMonitor(h,0,out dx,out dy)==0&&dx>0&&dy>0;}catch(EntryPointNotFoundException){}catch(DllNotFoundException){}
    Row q=new Row();q.x=i.monitor.L+(i.monitor.R-i.monitor.L)/2;q.y=i.monitor.T+(i.monitor.B-i.monitor.T)/2;q.primary=(i.flags&1)!=0;q.dpiKnown=known;q.dpiX=(int)dx;q.dpiY=(int)dy;list.Add(q);return true;
   };
   if(!EnumDisplayMonitors(IntPtr.Zero,IntPtr.Zero,cb,IntPtr.Zero))throw new InvalidOperationException("EnumDisplayMonitors failed");
   GC.KeepAlive(cb);
  }finally{if(old!=IntPtr.Zero)SetThreadDpiAwarenessContext(old);}
  return list.ToArray();
 }
}
'@
 $monitors=@([SmallBakeMonitor]::Read())
 if(!$monitors.Count){throw 'No real monitor available: do not invent DPI measurements'}
 # One actual monitor per effective DPI; unknown readings retained individually.
 $monitors=@($monitors|Sort-Object primary -Descending)
 if($OneMonitor){$monitors=@($monitors[0])}
 else{
  $seen=@{};$unique=@()
  foreach($m in $monitors){$k=if($m.dpiKnown){"dpi-$($m.dpiX)-$($m.dpiY)"}else{"unknown-$($m.x)-$($m.y)"};if(!$seen.ContainsKey($k)){$seen[$k]=$true;$unique+=,$m}}
  $monitors=$unique
 }
}else{
 $monitors=@(foreach($p in $MonitorPoint){if($p -notmatch '^(-?\d+),(-?\d+)$'){throw "Invalid monitor point $p"};[pscustomobject]@{x=[int]$Matches[1];y=[int]$Matches[2];dpiX=0;dpiY=0;dpiKnown=$false;primary=$false}})
}
$monitors|ConvertTo-Json -Depth 3|Set-Content -Encoding utf8 (Join-Path $root 'monitors.json')

function Write-IsolatedPrefs([string]$appdata){
 $dir=Join-Path $appdata 'CatCursorPure';New-Item -ItemType Directory $dir -Force|Out-Null
 # Small 55px, realtime first, genuine sound-capable normal settings, system pointer.
 @('black',([string]$Size),'1','fps=60','sounds=1','opacity=100','pointer=1','baked=0','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0')|Set-Content -Encoding ascii (Join-Path $dir 'preferences.txt')
}
function Trace-Read([string]$path){
 if(!(Test-Path -LiteralPath $path)){return @()}
 # A process may be writing the last record; incomplete record is not evidence.
 try{$raw=[IO.File]::ReadAllText($path)}catch{return @()}
 if(!$raw){return @()}
 $lines=@($raw -split '\r?\n')
 if($lines.Count -lt 2){return @()}
 if($lines[-1] -ne ''){$lines=@($lines[0..($lines.Count-2)])}
 $data=@($lines|Where-Object{$_ -ne ''}|ConvertFrom-Csv)
 $rows=@()
 foreach($r in $data){
  if(!$r.PSObject.Properties['seconds'] -or !$r.PSObject.Properties['phase']){continue}
  try {
   $n=[pscustomobject]@{seconds=[double]$r.seconds;phase=[string]$r.phase;baked_enabled=[int]$r.baked_enabled;baked_state=[int]$r.baked_state;done=[int]$r.done;total=[int]$r.total;dpi=[double]$r.dpi;scale=[double]$r.scale;frames=[long]$r.frames}
   if($n.seconds -lt 0 -or $n.baked_enabled -notin @(0,1) -or $n.baked_state -notin @(0,1,2,3) -or $n.done -lt 0 -or $n.total -lt 0 -or $n.done -gt $n.total){continue}
   foreach($field in @('private_mib','working_mib','cpu_s','handles','cache_entries','cache_pixel_bytes','cache_alloc_bytes','live_session','disk_ready')){
    if($r.PSObject.Properties[$field]){
     $n|Add-Member -NotePropertyName $field -NotePropertyValue ([string]$r.$field)
    }
   }
   $rows+=,$n
  }catch{continue}
 }
 return $rows
}
function Guard-Sample($p,[string]$exe){
 $gp=0L;$gw=0L;$gc=0.;$gn=0;$ids=@()
 # Source guard is a direct child, never a different independent same-name process.
 foreach($c in @(Get-CimInstance Win32_Process -Filter ("ParentProcessId="+$p.Id) -ErrorAction Stop)){
  if(!$c.ExecutablePath -or !$c.CommandLine){continue}
  if(![string]::Equals([IO.Path]::GetFullPath($c.ExecutablePath),$exe,[StringComparison]::OrdinalIgnoreCase)){continue}
  if($c.CommandLine -notmatch '(?i)(?:^|[\s"])--guard(?:[\s"]|$)'){continue}
  try{$g=Get-Process -Id ([int]$c.ProcessId) -ErrorAction Stop
   if($g.StartTime -lt $p.StartTime -or ![string]::Equals([IO.Path]::GetFullPath($g.Path),$exe,[StringComparison]::OrdinalIgnoreCase)){continue}
   $gp+=$g.PrivateMemorySize64;$gw+=$g.WorkingSet64;$gc+=$g.TotalProcessorTime.TotalSeconds;$gn++;$ids+=("$($g.Id):$($g.StartTime.Ticks)")
  }catch{continue}
 }
 [pscustomobject]@{private=$gp;working=$gw;cpu=$gc;count=$gn;identity=($ids -join ';')}
}
function Compute-Stats($rows){
 if($rows.Count -lt 2){return $null}
 $wall=[double]$rows[-1].wall_s-[double]$rows[0].wall_s
 if($wall -le 0){return $null}
 $weighted=0.;$weightedMain=0.;$weightedGuard=0.
 for($i=1;$i -lt $rows.Count;$i++){
  $dt=[double]$rows[$i].wall_s-[double]$rows[$i-1].wall_s
  $weighted+=$dt*($rows[$i].private_mib+$rows[$i-1].private_mib)/2
  $weightedMain+=$dt*($rows[$i].main_private_mib+$rows[$i-1].main_private_mib)/2
  $weightedGuard+=$dt*($rows[$i].guard_private_mib+$rows[$i-1].guard_private_mib)/2
 }
 $v=@($rows|ForEach-Object{[double]$_.private_mib}|Sort-Object)
 $j=($v.Count-1)*0.95;$k=[int][Math]::Floor($j);$p95=$v[$k]+($j-$k)*($v[[Math]::Min($k+1,$v.Count-1)]-$v[$k])
 $cpu=[double]$rows[-1].cpu_s-[double]$rows[0].cpu_s
 $identities=@($rows|Select-Object -ExpandProperty guard_identity -Unique)
 $validCpu=$cpu -ge 0 -and $identities.Count -eq 1
 [ordered]@{samples=$rows.Count;wall_s=$wall;private_mean_mib=$weighted/$wall;main_private_mean_mib=$weightedMain/$wall;guard_private_mean_mib=$weightedGuard/$wall;private_peak_mib=$v[-1];private_min_mib=$v[0];private_p95_mib=$p95;working_peak_mib=($rows|Measure-Object working_mib -Maximum).Maximum;cpu_seconds=if($validCpu){$cpu}else{$null};cpu_onecore_pct=if($validCpu){100*$cpu/$wall}else{$null};cpu_machine_pct=if($validCpu){100*$cpu/$wall/[Environment]::ProcessorCount}else{$null};handles_peak=($rows|Measure-Object handles -Maximum).Maximum;threads_peak=($rows|Measure-Object threads -Maximum).Maximum}
}
function Run-Process([string]$exe,[string]$dir,[string[]]$args0,[int]$timeout){
 New-Item -ItemType Directory $dir|Out-Null
 $trace=Join-Path $dir 'bake-lifecycle.csv'
 $sw=[Diagnostics.Stopwatch]::StartNew()
 $p=Start-Process -FilePath $exe -WorkingDirectory $dir -ArgumentList $args0 -PassThru
 $samples=[Collections.Generic.List[object]]::new();$lastGuard=$null;$lastGuardTime=-10.;$lastTrace=$null
 try{
  while($sw.Elapsed.TotalSeconds -lt $timeout){
   $p.Refresh();if($p.HasExited){break}
   $tr=@(Trace-Read $trace);if($tr.Count){$lastTrace=$tr[-1]}
   if($sw.Elapsed.TotalSeconds-$lastGuardTime -ge 1.0){$lastGuard=Guard-Sample $p $exe;$lastGuardTime=$sw.Elapsed.TotalSeconds}
   # A normal exit may race the OS sample; only ignore a disappearing PID if our original process actually exited. Exit status and complete phase coverage are still checked below.
   try {
    $v=Get-Process -Id $p.Id -ErrorAction Stop
    $s=[pscustomobject]@{
    wall_s=$sw.Elapsed.TotalSeconds;phase=if($lastTrace){$lastTrace.phase}else{'startup_unobserved'}
    trace_seconds=if($lastTrace){$lastTrace.seconds}else{$null}
    baked_enabled=if($lastTrace){$lastTrace.baked_enabled}else{$null}
    baked_state=if($lastTrace){$lastTrace.baked_state}else{$null}
    done=if($lastTrace){$lastTrace.done}else{$null};total=if($lastTrace){$lastTrace.total}else{$null}
    dpi=if($lastTrace){$lastTrace.dpi}else{$null};scale=if($lastTrace){$lastTrace.scale}else{$null}
    frames=if($lastTrace){$lastTrace.frames}else{$null}
    private_mib=($v.PrivateMemorySize64+$lastGuard.private)/1MB
    main_private_mib=$v.PrivateMemorySize64/1MB;guard_private_mib=$lastGuard.private/1MB;guard_count=$lastGuard.count;guard_identity=$lastGuard.identity
    working_mib=($v.WorkingSet64+$lastGuard.working)/1MB;cpu_s=$v.TotalProcessorTime.TotalSeconds+$lastGuard.cpu
    handles=$v.HandleCount;threads=$v.Threads.Count
   }
    $samples.Add($s)
   } catch {
    $p.Refresh()
    if($p.HasExited){break}
    throw
   }
   Start-Sleep -Milliseconds 250
  }
  $p.Refresh()
  if(!$p.HasExited){throw "QA process timed out: $($args0 -join ' ')"}
  if($p.ExitCode -ne 0){throw "QA process exited $($p.ExitCode): $($args0 -join ' ')"}
 }finally{
  if(!$p.HasExited){Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue;try{$p.WaitForExit(3000)|Out-Null}catch{}}
  if($samples.Count){$samples.ToArray()|Export-Csv -NoTypeInformation (Join-Path $dir 'samples.csv')}
 }
 $tr=@(Trace-Read $trace)
 if(!$tr.Count){throw 'Missing actual app lifecycle trace; no inferred phase claim'}
 [pscustomobject]@{trace=$tr;samples=$samples.ToArray()}
}
function Pack-Probe([string]$appdata,[double]$scale){
 $bits=([BitConverter]::DoubleToInt64Bits($scale)).ToString('x16')
 $path=Join-Path $appdata "CatCursorPure/frame-cache-v6/cat-0-$bits.ccrp"
 if(!(Test-Path -LiteralPath $path)){throw "Missing exact small-size cache pack (scale=$scale, $bits)"}
 $f=[IO.File]::OpenRead($path)
 try{$h=New-Object byte[] 24;$n=$f.Read($h,0,24)}finally{$f.Dispose()}
 if($n -ne 24 -or [Text.Encoding]::ASCII.GetString($h,0,8) -ne 'CCRP0006' -or [BitConverter]::ToUInt32($h,8) -ne 0 -or [BitConverter]::ToInt64($h,12) -ne [BitConverter]::DoubleToInt64Bits($scale) -or [BitConverter]::ToUInt32($h,20) -ne 1698){throw "Invalid exact v6 header: $path"}
 $item=Get-Item -LiteralPath $path
 [pscustomobject]@{name=$item.Name;bytes=$item.Length;sha=(Get-FileHash -Algorithm SHA256 $path).Hash.ToLowerInvariant();write_ticks=$item.LastWriteTimeUtc.Ticks}
}
$all=[Collections.Generic.List[object]]::new();$errors=[Collections.Generic.List[object]]::new();$oldAppdata=$env:LOCALAPPDATA
try{
 for($mi=0;$mi -lt $monitors.Count;$mi++){
  $m=$monitors[$mi]
  foreach($v in $versions){
   $dir=Join-Path $root "monitor-$mi/$($v.Name)";New-Item -ItemType Directory $dir -Force|Out-Null
   $appdata=Join-Path $dir 'appdata';Write-IsolatedPrefs $appdata;$env:LOCALAPPDATA=$appdata
   try{
    $cold=Run-Process $v.Exe (Join-Path $dir 'cold') @('--qa-small-bake-cold',[string]$m.x,[string]$m.y,[string]$ColdTimeoutSeconds) ($ColdTimeoutSeconds+30)
    $live=@($cold.trace|Where-Object{$_.phase -eq 'live' -and $_.baked_enabled -eq 0 -and $_.baked_state -eq 0})
    $building=@($cold.trace|Where-Object{$_.phase -eq 'cold_baking' -and $_.baked_enabled -eq 1 -and $_.baked_state -eq 1})
    $ready=@($cold.trace|Where-Object{$_.phase -eq 'cold_ready' -and $_.baked_enabled -eq 1 -and $_.baked_state -eq 2 -and $_.done -eq 1698 -and $_.total -eq 1698})
    if($live.Count -lt 2 -or ($live[-1].seconds-$live[0].seconds) -lt 10){throw 'Initial actual realtime phase not proven'}
    if(!$building.Count -or !$ready.Count -or $building[0].seconds -le $live[-1].seconds -or $ready[0].seconds -lt $building[0].seconds){throw 'Missing actual cold bake transition and completion'}
    $scale=$ready[-1].scale;$dpi=$ready[-1].dpi
    if($dpi -le 0 -or [Math]::Abs($scale-$dpi*$Size/200) -gt 1e-10){throw "Actual configured-size DPI/scale invalid: dpi=$dpi scale=$scale"}
    if(@($cold.trace|Where-Object{[Math]::Abs($_.scale-$scale) -gt 1e-10 -or [Math]::Abs($_.dpi-$dpi) -gt 1e-10}).Count){throw 'Unexpected display DPI changed within same cold run'}
    $prefs=Get-Content -LiteralPath (Join-Path $appdata 'CatCursorPure/preferences.txt') -Raw
    if($prefs -notmatch ("(?m)^$Size\s*$") -or $prefs -notmatch '(?m)^baked=1\s*$'){throw 'Actual apply_settings did not persist configured size+baked1'}
    $packBefore=Pack-Probe $appdata $scale
    $warm=Run-Process $v.Exe (Join-Path $dir 'warm') @('--qa-small-bake-warm',[string]$m.x,[string]$m.y,[string]$WarmSeconds) ($WarmSeconds+120)
    $wr=@($warm.trace|Where-Object{$_.phase -eq 'warm_ready' -and $_.baked_enabled -eq 1 -and $_.baked_state -eq 2 -and $_.done -eq 1698 -and $_.total -eq 1698})
    if($wr.Count -lt 2 -or ($wr[-1].seconds-$wr[0].seconds) -lt $WarmSeconds){throw 'No actual 90s or longer warm-ready trace'}
    if(@($warm.trace|Where-Object{$_.baked_state -eq 1 -and $_.done -gt 0}).Count){throw 'Warm run rebuilt frames instead of using inherited disk cache'}
    if(@($wr|Where-Object{[Math]::Abs($_.scale-$scale) -gt 1e-10 -or [Math]::Abs($_.dpi-$dpi) -gt 1e-10}).Count){throw 'Warm run changed actual DPI/scale'}
    $packAfter=Pack-Probe $appdata $scale
    if($packBefore.sha -ne $packAfter.sha -or $packBefore.write_ticks -ne $packAfter.write_ticks){throw 'Inherited disk pack changed during warm test'}
    $phaseStats=[ordered]@{};$diagnosticStats=[ordered]@{}
    foreach($phase in @('live','cold_baking','cold_ready','warm_ready')){
     $data=if($phase -eq 'warm_ready'){@($warm.samples|Where-Object{$_.phase -eq $phase -and $_.baked_state -eq 2})}else{@($cold.samples|Where-Object{$_.phase -eq $phase})}
     $phaseStats[$phase]=Compute-Stats $data
     $diag=if($phase -eq 'warm_ready'){$wr}else{@($cold.trace|Where-Object{$_.phase -eq $phase})}
     if($diag.Count -gt 1 -and $diag[0].PSObject.Properties['private_mib']){
      $diagPrivate=@($diag|ForEach-Object{[double]$_.private_mib})
      $diagDt=$diag[-1].seconds-$diag[0].seconds
      $diagCpu=[double]$diag[-1].cpu_s-[double]$diag[0].cpu_s
      $diagnosticStats[$phase]=[ordered]@{rows=$diag.Count;span_s=$diagDt;main_private_mib_mean=($diagPrivate|Measure-Object -Average).Average;main_private_mib_peak=($diagPrivate|Measure-Object -Maximum).Maximum;cpu_onecore_pct=if($diagDt -gt 0 -and $diagCpu -ge 0){100*$diagCpu/$diagDt}else{$null};cache_entries_peak=($diag|ForEach-Object{[double]$_.cache_entries}|Measure-Object -Maximum).Maximum;cache_pixel_bytes_peak=($diag|ForEach-Object{[double]$_.cache_pixel_bytes}|Measure-Object -Maximum).Maximum;cache_alloc_bytes_peak=($diag|ForEach-Object{[double]$_.cache_alloc_bytes}|Measure-Object -Maximum).Maximum;live_session_last=$diag[-1].live_session;disk_ready_last=$diag[-1].disk_ready}
     }
    }
    if(!$phaseStats['warm_ready'] -or $phaseStats['warm_ready'].wall_s -lt ($WarmSeconds-1.5)){throw 'Trace ready, but OS sample coverage too short for warm steady state'}
    $one=[pscustomobject]@{version=$v.Name;monitor_index=$mi;point=@($m.x,$m.y);dpi_factor=$dpi;dpi_percent=100*$dpi;scale=$scale;size=$Size;warm_requested_seconds=$WarmSeconds;warm_trace_seconds=($wr[-1].seconds-$wr[0].seconds);cold_bake_trace_seconds=($ready[0].seconds-$building[0].seconds);pack=$packBefore;pack_unchanged=$true;phase_stats=$phaseStats;inprocess_diagnostic_stats=$diagnosticStats}
    $all.Add($one);$one|ConvertTo-Json -Depth 7|Set-Content -Encoding utf8 (Join-Path $dir 'summary.json')
   }catch{
    $errors.Add([pscustomobject]@{version=$v.Name;monitor_index=$mi;error=$_.Exception.Message});Write-Warning "$($v.Name) monitor $mi : $($_.Exception.Message)"
   }
  }
 }
}finally{$env:LOCALAPPDATA=$oldAppdata}
$compare=[Collections.Generic.List[object]]::new()
foreach($c in $all.ToArray()|Where-Object{$_.version -ne 'v0.4-trace'}){
 $b=@($all.ToArray()|Where-Object{$_.version -eq 'v0.4-trace' -and $_.monitor_index -eq $c.monitor_index -and $_.dpi_factor -eq $c.dpi_factor -and $_.scale -eq $c.scale})
 if($b.Count -ne 1){$errors.Add([pscustomobject]@{version=$c.version;monitor_index=$c.monitor_index;error='No same-DPI comparable baseline'});continue}
 foreach($phase in @('live','cold_baking','cold_ready','warm_ready')){
  $bp=$b[0].phase_stats[$phase];$cp=$c.phase_stats[$phase];if(!$bp -or !$cp){continue}
  $compare.Add([pscustomobject]@{version=$c.version;monitor_index=$c.monitor_index;dpi_percent=$c.dpi_percent;scale=$c.scale;phase=$phase;base_private_mean_mib=$bp.private_mean_mib;candidate_private_mean_mib=$cp.private_mean_mib;meets65=($cp.private_mean_mib -le 65);meets30=($cp.private_mean_mib -le 30);base_cpu_onecore_pct=$bp.cpu_onecore_pct;candidate_cpu_onecore_pct=$cp.cpu_onecore_pct;cpu_not_higher=if($null -ne $bp.cpu_onecore_pct -and $null -ne $cp.cpu_onecore_pct){$cp.cpu_onecore_pct -le $bp.cpu_onecore_pct}else{$null}})
 }
}
[ordered]@{scope='Instrumented source builds; actual Windows monitor DPI and render/cache/apply-settings lifecycle; not equivalent to published hash or physical mouse/audio test';size=$Size;warm_seconds=$WarmSeconds;results=$all.ToArray();comparisons=$compare.ToArray();errors=$errors.ToArray()}|ConvertTo-Json -Depth 9|Set-Content -Encoding utf8 (Join-Path $root 'report.json')
$compare.ToArray()|Export-Csv -NoTypeInformation (Join-Path $root 'comparison.csv')
if($errors.Count){throw 'Incomplete small55 lifecycle results; see report.json'}
