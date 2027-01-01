[CmdletBinding()]
param([Parameter(Mandatory)][string]$Baseline,[Parameter(Mandatory)][string]$Candidate,[Parameter(Mandatory)][string]$CandidateSha,[Parameter(Mandatory)][string]$CandidateSource,[Parameter(Mandatory)][string]$SeedCache,[Parameter(Mandatory)][string]$SeedCacheSha,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop'
Add-Type -Path @((Join-Path $PSScriptRoot 'native-control.cs'),(Join-Path $PSScriptRoot 'settings-live.cs'))
. (Join-Path $PSScriptRoot 'common.ps1')
. (Join-Path $PSScriptRoot 'recovery-proof.ps1')
$contract=Get-Content -Raw (Join-Path $PSScriptRoot 'contract.json')|ConvertFrom-Json
if((Confirm-Arch) -ne 'x64'){throw 'x64 matched host only'}
$null=New-Item -ItemType Directory -Path $OutDir -Force
$root=(Resolve-Path -LiteralPath $OutDir).Path
$exe=(Resolve-Path -LiteralPath $Candidate).Path
if($CandidateSha -notmatch '^[a-f0-9]{64}$' -or $CandidateSource -notmatch '^[a-f0-9]{40}$' -or (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne $CandidateSha){throw 'wrong exact worker product bytes'}
$base=(Resolve-Path -LiteralPath $Baseline).Path
$baseSha='26724e7e57b77a730d9181142ac3c2739b3c20214da52042216ef0fd9b9039ce'
if((Get-FileHash $base -Algorithm SHA256).Hash.ToLowerInvariant() -ne $baseSha){throw 'wrong exact b91 baseline bytes'}
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Globalization;
using System.Collections.Generic;
using System.Text;
public sealed class CPSettingsSampler : IDisposable {
 [DllImport("user32.dll")] static extern uint GetGuiResources(IntPtr p,uint kind);
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
 struct PE {public uint size,usage,pid;public IntPtr heap;public uint module,threads,parent;public int priority;public uint flags;[MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)]public string name;}
 [DllImport("kernel32.dll",SetLastError=true)]static extern IntPtr CreateToolhelp32Snapshot(uint flags,uint pid);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool Process32FirstW(IntPtr h,ref PE e);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool Process32NextW(IntPtr h,ref PE e);
 [DllImport("kernel32.dll")]static extern bool CloseHandle(IntPtr h);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool QueryFullProcessImageNameW(IntPtr h,uint flags,StringBuilder s,ref uint n);
 delegate bool EnumProc(IntPtr hwnd,IntPtr arg);
 [DllImport("user32.dll")]static extern bool EnumWindows(EnumProc p,IntPtr arg);
 [DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")]static extern bool IsIconic(IntPtr h);
 [DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassNameW(IntPtr h,StringBuilder s,int n);
 bool SettingsVisible(){
  bool visible=false;
  EnumWindows(delegate(IntPtr h,IntPtr arg){uint id;GetWindowThreadProcessId(h,out id);
   if(id==(uint)p.Id&&IsWindowVisible(h)&&!IsIconic(h)){var n=new StringBuilder(256);GetClassNameW(h,n,n.Capacity);if(n.ToString()=="CatCursorRust.ModernSettings.v4"){visible=true;return false;}}
   return true;
  },IntPtr.Zero);return visible;
 }
 sealed class Children{public long priv,ws,cpuMs,guardPrivate,guardWs,workerPrivate,workerWs;public uint gdi,user;public int count,guardCount,workerCount;public List<string> ids=new List<string>(),workerIds=new List<string>();}
 Children ReadChildren(){
  var result=new Children();var h=CreateToolhelp32Snapshot(2,0);
  if(h==new IntPtr(-1))throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error(),"process list");
  try{
   var e=new PE{size=(uint)Marshal.SizeOf(typeof(PE))};
   if(!Process32FirstW(h,ref e))throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error(),"process first");
   do{if(e.parent!=(uint)p.Id||e.pid==0)continue;
    try{using(var child=Process.GetProcessById((int)e.pid)){
      if(child.HasExited)continue;var path=new StringBuilder(32768);uint len=(uint)path.Capacity;
      if(!QueryFullProcessImageNameW(child.Handle,0,path,ref len)){if(child.HasExited)continue;throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error(),"child image identity");}
      if(!String.Equals(Path.GetFullPath(path.ToString()),expected,StringComparison.OrdinalIgnoreCase))throw new InvalidOperationException("unexpected child path "+path);
      child.Refresh();if(child.HasExited)continue;
      long pv=child.PrivateMemorySize64,ws=child.WorkingSet64,ms=(long)child.TotalProcessorTime.TotalMilliseconds;
      uint g=GetGuiResources(child.Handle,0),u=GetGuiResources(child.Handle,1);
      result.priv+=pv;result.ws+=ws;result.cpuMs+=ms;result.gdi+=g;result.user+=u;result.count++;result.ids.Add(e.pid.ToString(CultureInfo.InvariantCulture));
      if(e.pid==(uint)guardPid){result.guardPrivate+=pv;result.guardWs+=ws;result.guardCount++;}
      else{result.workerPrivate+=pv;result.workerWs+=ws;result.workerCount++;result.workerIds.Add(e.pid.ToString(CultureInfo.InvariantCulture));}
    }}catch(ArgumentException){/* exited during read */}catch(InvalidOperationException ex){if(ex.Message.StartsWith("unexpected child path"))throw;/* exited during read */}catch(System.ComponentModel.Win32Exception){bool gone=false;try{using(var again=Process.GetProcessById((int)e.pid)){gone=again.HasExited;}}catch(ArgumentException){gone=true;}if(!gone)throw;}
   }while(Process32NextW(h,ref e));
  }finally{CloseHandle(h);}return result;
 }
 readonly Process p; readonly string expected; readonly Thread worker; readonly StreamWriter file; readonly Stopwatch clock=Stopwatch.StartNew(); readonly object gate=new object();
 volatile bool stopped; volatile int guardPid; string state="startup"; int cycle; Exception error;
 readonly Dictionary<int,HashSet<string>> seenWorkers=new Dictionary<int,HashSet<string>>();
 public CPSettingsSampler(int pid,string path,string exe){
  p=Process.GetProcessById(pid);expected=Path.GetFullPath(exe);file=new StreamWriter(path);file.AutoFlush=true;file.WriteLine("elapsed_ms,cycle,stage,private_bytes,working_set_bytes,peak_ws_bytes,gdi,user,handles,threads,cpu_ms,settings_visible,child_count,child_pids,child_private_bytes,child_working_set_bytes,child_gdi,child_user,child_cpu_ms,group_private_bytes,group_working_set_bytes,guard_count,guard_private_bytes,guard_ws_bytes,worker_count,worker_pids,worker_private_bytes,worker_ws_bytes");
  worker=new Thread(Run);worker.IsBackground=true;worker.Start();
 }
 public void Stage(int cycle,string stage){lock(gate){this.cycle=cycle;this.state=stage;}}
 public void SetGuard(int pid){guardPid=pid;}
 public string[] ObservedWorkers(int c){lock(gate){return seenWorkers.TryGetValue(c,out var set)?new List<string>(set).ToArray():new string[0];}}
 void Run(){try{while(!stopped){
  int c;string s;lock(gate){c=cycle;s=state;}
  p.Refresh();if(p.HasExited)break;
  long priv=p.PrivateMemorySize64,ws=p.WorkingSet64;var children=ReadChildren();
  if(c>0&&children.workerCount>0){lock(gate){HashSet<string> set;if(!seenWorkers.TryGetValue(c,out set)){set=new HashSet<string>();seenWorkers[c]=set;}foreach(var id in children.workerIds)set.Add(id);}}
  file.WriteLine(String.Format(CultureInfo.InvariantCulture,"{0},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10:F3},{11},{12},{13},{14},{15},{16},{17},{18},{19},{20},{21},{22},{23},{24},{25},{26},{27}",clock.ElapsedMilliseconds,c,s,priv,ws,p.PeakWorkingSet64,GetGuiResources(p.Handle,0),GetGuiResources(p.Handle,1),p.HandleCount,p.Threads.Count,p.TotalProcessorTime.TotalMilliseconds,SettingsVisible()?1:0,children.count,String.Join(";",children.ids),children.priv,children.ws,children.gdi,children.user,children.cpuMs,priv+children.priv,ws+children.ws,children.guardCount,children.guardPrivate,children.guardWs,children.workerCount,String.Join(";",children.workerIds),children.workerPrivate,children.workerWs));
  Thread.Sleep(s=="opening_from_real_tray"?50:100);
 }}catch(Exception e){error=e;}}
 public void Dispose(){stopped=true;worker.Join();file.Dispose();p.Dispose();if(error!=null)throw new Exception("sampler failed",error);}
}
'@
$records=[Collections.Generic.List[object]]::new()
function Record($r){$records.Add($r);Write-Host ('CP_MEM '+($r|ConvertTo-Json -Depth 10 -Compress))}
function Assert-Ui($p,$exe,[bool]$needOpen){
 $hw=[V130LiveSettings]::Root($p,$exe)
 if(($hw -ne [IntPtr]::Zero) -ne $needOpen){throw 'actual settings HWND visibility not as expected'}
 return $hw
}
function Stay($p,$exe,$sam,[int]$cycle,[string]$stage,[int]$seconds,[bool]$opened){
 $sam.Stage($cycle,$stage)
 $h=Assert-Ui $p $exe $opened
 $dpi=if($opened){[V130LiveSettings]::Dpi($p,$exe)}else{0}
 $fg=if($opened){[V120ThemeControl]::Foreground($h)}else{$false}
 Start-Sleep -Seconds $seconds
 [void](Assert-Ui $p $exe $opened)
 $guard=@(Children-Guard $p $exe);if($guard.Count -ne 1 -or $guard[0] -ne $script:ExpectedGuard){throw 'expected same one guard; worker must be gone after visible/open/close settle'}
 $r=Own-Resources $p $exe;$p.Refresh()
 Record ([ordered]@{build=$script:label;cycle=$cycle;stage=$stage;duration_s=$seconds;dpi=$dpi;foreground=$fg;hwnd=$h.ToInt64();working_set_mib=$p.WorkingSet64/1MB;peak_ws_mib=$p.PeakWorkingSet64/1MB;values=$r})
}
$save=$env:LOCALAPPDATA;$p=$null;$sam=$null;$initial=$null;$reg=$null;$path=$base;$profile=$null;$seed=$null;$fixtureStarted=$false;$script:MemoryABSampler=$null;$script:MemoryABCycle=0;$script:ExpectedGuard=0
$script:cacheNamespace='frame-cache-v9-ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
$script:cacheName=('cat-0-{0:x16}.ccrp' -f [BitConverter]::DoubleToInt64Bits(78.0/200.0))
function Cache-Dir($profile){return (Join-Path (Join-Path $profile.data 'CatCursorPure') $script:cacheNamespace)}
function Cache-File($profile){return (Join-Path (Cache-Dir $profile) $script:cacheName)}
function Assert-Header([string]$file){
 $f=[IO.File]::OpenRead($file)
 try{$b=[byte[]]::new(88);if($f.Read($b,0,$b.Length) -ne 88){throw 'cache header length'}
  if([Text.Encoding]::ASCII.GetString($b,0,8) -cne 'CCRP0009' -or [BitConverter]::ToUInt32($b,8) -ne 0 -or [BitConverter]::ToUInt64($b,12) -ne [uint64][BitConverter]::DoubleToInt64Bits(78.0/200.0) -or [BitConverter]::ToUInt32($b,20) -ne 5192 -or [Text.Encoding]::ASCII.GetString($b,24,64) -cne 'ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'){throw 'not exact black78x64 pinned pack'}
 }finally{$f.Dispose()}
}
function Assert-WarmUnchanged($profile,$expected){
 $cache=Cache-File $profile
 if(!(Test-Path -LiteralPath $cache -PathType Leaf)){throw 'warm exact target missing'}
 $f=Get-Item -LiteralPath $cache
 if($f.Length -ne $expected.bytes -or $f.LastWriteTimeUtc.Ticks -ne $expected.ticks -or (Get-FileHash -LiteralPath $cache -Algorithm SHA256).Hash -ne $expected.sha256){throw 'warm cache changed/rebaked'}
 if(@(Get-ChildItem -LiteralPath (Cache-Dir $profile) -File -Filter '*.ccrp').Count -ne 1){throw 'multiple cache targets unexpectedly baked'}
}
function Close-Window($p,$path){
 [V130LiveSettings]::Close($p,$path);$sw=[Diagnostics.Stopwatch]::StartNew()
 while([V130LiveSettings]::Root($p,$path) -ne [IntPtr]::Zero){if($sw.Elapsed.TotalSeconds -gt 10){throw 'real close timeout'};Start-Sleep -Milliseconds 100}
}
function Prepare-Seed{
 $script:profile=New-Profile $root 'warm-seed' 1 $true
 $source=(Resolve-Path -LiteralPath $SeedCache).Path
 Assert-Header $source
 if((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant() -ne $SeedCacheSha){throw 'wrong exact previous QA warm cache'}
 $target=Cache-File $profile
 New-Item -ItemType Directory -Path (Cache-Dir $profile)|Out-Null
 Copy-Item -LiteralPath $source -Destination $target
 # Only the canonical cache is authoritative. The sidecar may rebuild its
 # index/mtime after extraction; any CCRP mutation or extra target fails.
 $file=Get-Item -LiteralPath $target
 $seedProof=[ordered]@{path=$target;sha256=(Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash;bytes=$file.Length;ticks=$file.LastWriteTimeUtc.Ticks;frames=5192}
 Record ([ordered]@{stage='reused-real-seed-cache';proof=$seedProof;profile='black78, 100% DPI x64, prior actual bake exact same bytes; zero new bake requested'})
 $script:p=Start-Owned $base $script:profile
 if(!(Wait-Control $p $base)){throw 'actual seed owner unavailable'}
 Start-Sleep -Seconds 3
 Assert-WarmUnchanged $profile $seedProof
 if((Invoke-MenuSettings $p $base $false) -ne 'modern'){throw 'cannot use actual consent Settings'}
 [void][V130LiveSettings]::Click($p,$base,2191)
 [void][V130LiveSettings]::Click($p,$base,2167)
 $m=Wait-Modal $p $base $contract 'confirm'
 if(!$m.HasOk -or !$m.HasCancel -or $m.DefaultButton -ne 2){throw 'actual consent prompt safety mismatch'}
 if(Test-Pending $profile $contract){throw 'preconfirmation wrote recovery journal'}
 [V120ThemeControl]::Answer($p,$base,$m,1)
 [void](Wait-State $p $base $profile $initial $reg 'actual-explicit-fixture-consent' 'theme' $true 1)
 if(@(Children-Guard $p $base).Count -ne 1 -or !(Test-Pending $profile $contract)){throw 'actual theme guard/protected recovery missing'}
 Close-Window $p $base
 [void](Finish-Exit $p $base $initial $reg $false)
 $script:p=$null
 if(Test-Pending $profile $contract){throw 'fixture clean exit left protected journal'}
 if(!(Read-Prefs $profile).enabled){throw 'real consent did not persist for restart'}
 Assert-WarmUnchanged $profile $seedProof
 return [ordered]@{profile=$profile;cache=$seedProof}
}
function Clone-Seed($seed,[string]$label){
 $q=New-Profile $root ($label+'-profile') 1 $true
 Copy-Item -LiteralPath $seed.profile.prefs -Destination $q.prefs -Force
 $dest=Cache-Dir $q
 New-Item -ItemType Directory -Path $dest|Out-Null
 $dst=Cache-File $q
 Copy-Item -LiteralPath $seed.cache.path -Destination $dst
 [IO.File]::SetLastWriteTimeUtc($dst,[DateTime]::new($seed.cache.ticks,[DateTimeKind]::Utc))
 $ix=[IO.Path]::ChangeExtension($seed.cache.path,'.ccri')
 if(Test-Path -LiteralPath $ix -PathType Leaf){$to=[IO.Path]::ChangeExtension($dst,'.ccri');Copy-Item -LiteralPath $ix -Destination $to;[IO.File]::SetLastWriteTimeUtc($to,(Get-Item -LiteralPath $ix).LastWriteTimeUtc)}
 Assert-WarmUnchanged $q $seed.cache
 return $q
}
try{
 $system=Get-CimInstance Win32_OperatingSystem;$cpu=Get-CimInstance Win32_Processor
 Record ([ordered]@{stage='host';host=$env:RUNNER_NAME;OS=$system.Caption;OS_version=$system.Version;arch=(Confirm-Arch);cpu=@($cpu|Select-Object Name,NumberOfCores,NumberOfLogicalProcessors);profile='black 78 DIP System pointer 60FPS sounds=0 alpha=100 baked=1 exact actual warm cache shared updates=0 autoquiet=0 enhanced=0 theme=1 actual consent; ordinary app; no synthetic mouse'})
 $initial=Snap-Roles;Check-AllRolesObservable $initial;$reg=Registry-Snapshot
 if(Test-Pending $null $contract){throw 'refuse existing recovery journal'}
 $fixtureStarted=$true
 $seed=Prepare-Seed
 foreach($variant in @(@{label='v1.3-b91';exe=$base;sha=$baseSha;source='b91b2ebe83d32056569468895e85e57ad5a52751'},@{label='v1.3-worker';exe=$exe;sha=$CandidateSha;source=$CandidateSource})){
  $script:label=$variant.label;$path=$variant.exe;$profile=Clone-Seed $seed $variant.label
  $profileHash=(Get-FileHash -LiteralPath $profile.prefs -Algorithm SHA256).Hash
  Record @{build=$script:label;stage='exact-artifact';source=$variant.source;sha256=$variant.sha;bytes=(Get-Item $path).Length;identical_initial_preferences_sha=$profileHash}
  $p=Start-Owned $path $profile;$sam=[CPSettingsSampler]::new($p.Id,(Join-Path $root ($variant.label+'.csv')),$path);$script:MemoryABSampler=$sam
  if(!(Wait-Control $p $path)){throw 'normal app owner HWND unavailable'}
  [void](Wait-State $p $path $profile $initial $reg ($script:label+'-warm-theme-startup') 'theme' $true 1)
  $guards=@(Children-Guard $p $path);if($guards.Count -ne 1){throw 'normal warm startup theme guard unavailable'}
  $script:ExpectedGuard=$guards[0];$sam.SetGuard($script:ExpectedGuard)
  Record @{build=$script:label;stage='warm-theme-verified';main_pid=$p.Id;guard_pid=$script:ExpectedGuard;exact_cache_sha256=$seed.cache.sha256}
  Assert-WarmUnchanged $profile $seed.cache
  Stay $p $path $sam 0 'cold_closed_baseline' 10 $false
  foreach($cycle in 1..3){
   $script:MemoryABCycle=$cycle;$sam.Stage($cycle,'menu_helper_preparation')
   try{$ui=Invoke-MenuSettings $p $path $false}catch{Record @{build=$script:label;cycle=$cycle;stage='UNTESTED_HOSTED_TRAY';error=$_.Exception.Message};throw}
   if($ui -ne 'modern'){throw 'actual modern settings unavailable (legacy fallback is not equivalent)'}
   [void](Assert-Ui $p $path $true)
   $z=[V130LiveSettings]::Control($p,$path,2190);if(!$z.Visible -or $z.Name -notmatch ': Selected$'){throw 'appearance tab not active'}
   Stay $p $path $sam $cycle 'appearance_settle' 5 $true
   Stay $p $path $sam $cycle 'appearance' 5 $true
   $observed=@($sam.ObservedWorkers($cycle))
   if(($script:label -eq 'v1.3-worker' -and $observed.Count -lt 1) -or ($script:label -eq 'v1.3-b91' -and $observed.Count -ne 0)){throw 'actual production startup worker observation mismatch, do not claim benefit'}
   Record @{build=$script:label;cycle=$cycle;stage='actual-production-worker-observed';worker_pids=$observed;only_guard_after_open=$true}
   $sam.Stage($cycle,'performance_switch')
   [void][V130LiveSettings]::Click($p,$path,2193)
   Stay $p $path $sam $cycle 'performance_settle' 5 $true
   Stay $p $path $sam $cycle 'performance' 5 $true
   if($cycle -eq 1){$sam.Stage($cycle,'capture_actual_performance');$cap=[V130LiveSettings]::Capture($p,$path,$false,(Join-Path $root ($script:label+'-performance.bmp')),$false);Record @{build=$script:label;stage='actual-ready-memory-screen';capture=$cap}}
   $sam.Stage($cycle,'closing')
   [V130LiveSettings]::Close($p,$path)
   $sw=[Diagnostics.Stopwatch]::StartNew()
   while([V130LiveSettings]::Root($p,$path) -ne [IntPtr]::Zero){if($sw.Elapsed.TotalSeconds -gt 10){throw 'real close timed out'};Start-Sleep -Milliseconds 100}
   Stay $p $path $sam $cycle 'closed_0_to_15s' 15 $false
   Stay $p $path $sam $cycle 'closed_15_to_30s' 15 $false
   $sam.Stage($cycle,'post_close_verify')
   if(!(Scheme-AllTheme $initial (Snap-Roles)) -or !(Read-Prefs $profile).enabled){throw 'actual persisted theme unexpectedly disabled/changed'}
   [void](Assert-Registry $reg);Assert-WarmUnchanged $profile $seed.cache
  }
  $sam.Dispose();$sam=$null;$script:MemoryABSampler=$null
  [void](Finish-Exit $p $path $initial $reg $false)
  if(Test-Pending $profile $contract){throw 'clean exit recovery record remains'}
  Record @{build=$script:label;stage='exit';code=$p.ExitCode;guard_exited=$true;restored=$true}
  $p=$null
  Start-Sleep -Seconds 2
  No-OtherPets
 }
 $after=Registry-Snapshot
 if(!(Scheme-Same $initial (Snap-Roles)) -or $after.sha256 -ne $reg.sha256){throw 'global scheme/registry changed'}
 Record @{stage='PASS';physical_windows_tested=$false;comparison='one x64 hosted runner sequential AB, 3 repeated actual Appearance/Performance open and close cycles; both actual warm same-byte cache and real theme ON; previously generated seed, no additional bake; 100ms sampled group (WS sum not deduplicated); only verified guard while main alive; no orphan worker'
  global_cursor_unchanged=$true}
}finally{
 $cleanupProblem=$null
 try{if($sam){try{$sam.Dispose()}catch{$cleanupProblem=$_.Exception.Message};$sam=$null};$script:MemoryABSampler=$null
  if($p -and !$p.HasExited){
   try{[void](Finish-Exit $p $path $initial $reg $false)}catch{
    $cleanupProblem="owned app graceful cleanup: "+$_.Exception.Message
    [V120ThemeControl]::Verify($p,$path)
    if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(10000)}
    Start-Sleep -Seconds 5
   }
  }
  if($fixtureStarted){
   $clock=[Diagnostics.Stopwatch]::StartNew()
   do{$now=Snap-Roles;if(Scheme-Same $initial $now){break};Start-Sleep -Milliseconds 200}while($clock.Elapsed.TotalSeconds -lt 10)
   if(!(Scheme-Same $initial $now)){
     $cleanupProblem='emergency hosted original scheme reload was needed'
     Record @{stage='FAILED_EMERGENCY_RESTORE';scope='hosted-only fixture original role reload'}
     [void][V120ThemeControl]::ReloadScheme();Start-Sleep -Milliseconds 500
   }
   if(!(Scheme-Same $initial (Snap-Roles)) -or (Registry-Snapshot).sha256 -ne $reg.sha256 -or (Test-Pending $null $contract)){$cleanupProblem='original scheme/registry or journal final mismatch'}
   try{No-OtherPets}catch{$cleanupProblem='owned process/guard/worker not fully exited: '+$_.Exception.Message}
  }
 }catch{$cleanupProblem=$_.Exception.Message}finally{
  $env:LOCALAPPDATA=$save
  if($cleanupProblem){Record @{stage='FAIL_FINAL_RECOVERY';error=$cleanupProblem}}
  $records|ConvertTo-Json -Depth 12|Set-Content (Join-Path $root 'stages.json')
 }
 if($cleanupProblem){throw $cleanupProblem}
}