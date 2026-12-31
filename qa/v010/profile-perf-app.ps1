[CmdletBinding()]
param(
  [Parameter(Mandatory=$true)][string]$Exe,
  [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedSha256,
  [Parameter(Mandatory=$true)][string]$OutDir,
  [ValidateRange(0,14)][int]$Coat=14,
  [ValidateSet('55','78','116')][int]$Size=55,
  [ValidateRange(10,7200)][int]$MonitorSeconds=1200,
  [ValidateRange(1,10)][int]$SampleSeconds=5,
  [ValidateRange(0,120)][int]$MotionProbeSeconds=0,
  [ValidateRange(60,1800)][int]$BakeTimeoutSeconds=900,
  [switch]$LegacyV081,
  [string]$OldCacheFrom='',
  [ValidateRange(10,120)][int]$WarmRestartSeconds=15,
  [switch]$ControlledWarmOnly,
  [ValidateSet('all','active60','idle','baked-warm','warm-seed','normal-cold')][string]$ControlledPhase='all',
  [string]$WarmSeedPath='',
  [string]$WarmSeedSha256='',
  [switch]$WaitColdProfile
)
# No network/update checks, auto-start, cursor modification or input injection.
# The only launched executables are the caller's verified target and whatever
# it normally launches; each run has an exclusive LOCALAPPDATA.
# Real normal-mode motion during the long monitor is uncontrolled. Benchmark
# mode uses the application's own fixed black/default-size trajectory.
$ErrorActionPreference='Stop'
if([IntPtr]::Size -ne 8){throw 'This QA requires 64-bit Windows PowerShell or pwsh'}
$Exe=(Resolve-Path -LiteralPath $Exe).Path
$actual=(Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash.ToLowerInvariant()
if($actual -ne $ExpectedSha256.ToLowerInvariant()){throw 'Executable SHA-256 does not match expected candidate'}
$keys=@('black','orange','calico','golden','panda','maodie','dog','pug','dachshund','retriever','hamster','rabbit','silver','devon','longhair')
$counts=@(5192,5192,1698,1698,1698,1698,1698,1698,1698,1698,1698,1698,5554,5531,5520)
$packDigest='ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
$magic='CCRP0009';$rev='frame-cache-v9-'+$packDigest;$headerBytes=88
if($LegacyV081){$magic='CCRP0008';$rev='frame-cache-v8';$headerBytes=24}
if($LegacyV081 -and $OldCacheFrom){throw 'OldCacheFrom is only for the candidate migration test'}
if($ControlledWarmOnly){
  if($ControlledPhase -ne 'all'){throw 'Choose one controlled selector'}
  $ControlledPhase='baked-warm'
}
if($ControlledPhase -ne 'all' -and ($OldCacheFrom -or $MotionProbeSeconds)){throw 'Controlled phase cannot replace migration or real motion tests'}
if($WarmSeedPath -or $WarmSeedSha256){
  if($ControlledPhase -ne 'baked-warm' -or !$WarmSeedPath -or $WarmSeedSha256 -notmatch '^[a-fA-F0-9]{64}$'){throw 'A seed must be an exact SHA-verified committed pack for warm-only repetitions'}
}
# Refuse to touch unrelated instances or compete for the app's singleton/tray.
$leaf=[IO.Path]::GetFileNameWithoutExtension($Exe)
$other=@(Get-Process | Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -eq $leaf})
if($other.Count -gt 0){throw 'Other CatCursor process is active. Close it before this QA.'}
$out=[IO.Path]::GetFullPath($OutDir)
if(Test-Path -LiteralPath $out){throw 'QA output must be a brand-new directory'}
New-Item -ItemType Directory $out|Out-Null
$oldHome=$env:LOCALAPPDATA
$all=[Collections.Generic.List[object]]::new()
$summaries=[Collections.Generic.List[object]]::new()
$stops=[Collections.Generic.List[object]]::new()
if(-not ('CatCursorV18QaNative' -as [type])){
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class CatCursorV18QaNative {
  private delegate bool E(IntPtr h, IntPtr l);
  [DllImport("user32")] private static extern bool EnumWindows(E e,IntPtr p);
  [DllImport("user32")] private static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
  [DllImport("user32",CharSet=CharSet.Unicode)] private static extern int GetClassNameW(IntPtr h,StringBuilder s,int n);
  [DllImport("user32", EntryPoint="GetWindowLongPtrW")] private static extern IntPtr GetWindowLongPtr64(IntPtr h,int i);
  [DllImport("user32",ExactSpelling=true)] private static extern bool PostMessageW(IntPtr h,uint msg,IntPtr w,IntPtr l);
  [DllImport("user32",ExactSpelling=true,SetLastError=true)] private static extern IntPtr SendMessageTimeoutW(IntPtr h,uint msg,IntPtr w,IntPtr l,uint flags,uint timeout,out UIntPtr result);
  [DllImport("user32")] public static extern uint GetGuiResources(IntPtr h,uint flag);
  [DllImport("kernel32",ExactSpelling=true,CharSet=CharSet.Unicode,SetLastError=true)] private static extern bool QueryFullProcessImageNameW(IntPtr h,uint flags,StringBuilder path,ref uint size);
  public static string ImagePath(IntPtr handle){
    var path=new StringBuilder(32768);uint size=(uint)path.Capacity;
    return QueryFullProcessImageNameW(handle,0,path,ref size)?path.ToString():String.Empty;
  }
  [StructLayout(LayoutKind.Sequential)] private struct RECT { public int left,top,right,bottom; }
  [DllImport("user32")] private static extern bool GetWindowRect(IntPtr h,out RECT r);
  [DllImport("user32")] private static extern bool IsWindowVisible(IntPtr h);
  public static string DescribeVisibleLayers(uint pid){
    var states=new List<string>();
    EnumWindows(delegate(IntPtr h,IntPtr l){
      uint p;GetWindowThreadProcessId(h,out p);
      if(p!=pid||!IsWindowVisible(h)||(GetWindowLongPtr64(h,-20).ToInt64()&0x80000L)==0)return true;
      var s=new StringBuilder(128);
      if(GetClassNameW(h,s,s.Capacity)==0||s.ToString()!="CatCursorRust.Native.v1")return true;
      RECT r;if(GetWindowRect(h,out r))states.Add(String.Format("{0}x{1}@{2},{3}",r.right-r.left,r.bottom-r.top,r.left,r.top));
      return true;
    },IntPtr.Zero);
    states.Sort(StringComparer.Ordinal);return String.Join(";",states.ToArray());
  }
  // WM_NULL is read-only and inspects responsiveness only for this QA
  // child's unique control window. -1=no window (startup), -2=timeout/error.
  public static double PingControl(uint pid){
    IntPtr found=IntPtr.Zero;int count=0;
    EnumWindows(delegate(IntPtr h,IntPtr l){
      uint p;GetWindowThreadProcessId(h,out p);if(p!=pid)return true;
      var s=new StringBuilder(128);
      if(GetClassNameW(h,s,s.Capacity)==0||s.ToString()!="CatCursorRust.Native.v1")return true;
      if((GetWindowLongPtr64(h,-20).ToInt64()&0x80000L)!=0)return true;
      found=h;count++;return true;
    },IntPtr.Zero);
    if(count!=1)return -1;
    UIntPtr value;var watch=System.Diagnostics.Stopwatch.StartNew();
    return SendMessageTimeoutW(found,0,IntPtr.Zero,IntPtr.Zero,3,500,out value)==IntPtr.Zero?-2:watch.Elapsed.TotalMilliseconds;
  }
  // Only post WM_CLOSE to the verified unique, non-layered control hwnd owned
  // by the specific QA child. Never touch another instance or the user's shell.
  public static bool TryClose(uint pid){
    IntPtr found=IntPtr.Zero;int count=0;
    EnumWindows(delegate(IntPtr h,IntPtr l){
      uint p;GetWindowThreadProcessId(h,out p);
      if(p!=pid)return true;
      var s=new StringBuilder(128);
      if(GetClassNameW(h,s,s.Capacity)==0||s.ToString()!="CatCursorRust.Native.v1")return true;
      if((GetWindowLongPtr64(h,-20).ToInt64()&0x80000L)!=0)return true;
      found=h;count++;return true;
    },IntPtr.Zero);
    return count==1&&PostMessageW(found,0x10,IntPtr.Zero,IntPtr.Zero);
  }
}
'@
}
function Write-Prefs([string]$root,[int]$coatId,[int]$sizePx,[bool]$baked){
  $dir=Join-Path $root 'CatCursorPure';New-Item -ItemType Directory $dir -Force|Out-Null
  @($keys[$coatId],"$sizePx",'0','fps=60','sounds=0','opacity=100','pointer=1',
    ('baked='+[int]$baked),'updates=0','updates_schema=1','language=en','rate=60','autoquiet=0') |
    Set-Content -Encoding ascii (Join-Path $dir 'preferences.txt')
}
function Launch([string]$wd,$arg){
  $sp=@{FilePath=$Exe;WorkingDirectory=$wd;PassThru=$true}
  if($arg){$sp.ArgumentList=$arg}
  Start-Process @sp
}
function Assert-Own($p){
  # Process.Path (PowerShell MainModule lookup) may be empty while Windows
  # starts/exits an executable. Query the already-owned Process HANDLE, not
  # process name/PID re-resolution; retry startup only for a bounded interval.
  $lookup=[Diagnostics.Stopwatch]::StartNew()
  do{
    $p.Refresh()
    if($p.HasExited){throw "QA child exited unexpectedly ($($p.ExitCode))"}
    $image=''
    try{$image=[CatCursorV18QaNative]::ImagePath($p.Handle)}
    catch{if($p.HasExited){throw};$image=''}
    if(![string]::IsNullOrWhiteSpace($image)){
      if(![string]::Equals([IO.Path]::GetFullPath($image),$Exe,[StringComparison]::OrdinalIgnoreCase)){throw 'QA child executable identity changed'}
      return
    }
    Start-Sleep -Milliseconds 25
  }while($lookup.Elapsed.TotalMilliseconds -lt 1000)
  $p.Refresh()
  if($p.HasExited){throw "QA child exited unexpectedly ($($p.ExitCode))"}
  throw 'Could not verify owned QA child image from Process.Handle within 1 second'
}
function Stop-Owned($p,[string]$phase){
  if($null -eq $p){return}
  $method='already-exited'
  if(!$p.HasExited){
    try{
      Assert-Own $p
      $requested=[CatCursorV18QaNative]::TryClose([uint32]$p.Id)
      if($requested -and $p.WaitForExit(15000)){$method='native-control-WM_CLOSE'}
      elseif(!$p.HasExited){
        # Isolated prefs force system pointer and disable adaptive shapes.
        # If graceful exit cannot finish, only terminate this exact launched
        # child (not all processes by name); record it as a cleanup fallback.
        Assert-Own $p
        Stop-Process -Id $p.Id -Force
        [void]$p.WaitForExit(5000)
        $method='forced-owned-child-cleanup'
      }else{$method='exited-during-close'}
    }catch{
      $method='cleanup-failed: '+$_.Exception.Message
    }
  }
  $stops.Add([pscustomobject]@{phase=$phase;method=$method;exited=$p.HasExited})
  if(!$p.HasExited){throw "Could not safely stop own QA child ($phase)"}
}
function Guard-Count($p){
  # Scope Win32_Process queries to direct children of the known QA PID only.
  $children=@(Get-CimInstance -ClassName Win32_Process -Filter ("ParentProcessId="+$p.Id))
  $guards=@($children|Where-Object{
    $_.ExecutablePath -and [string]::Equals([IO.Path]::GetFullPath($_.ExecutablePath),$Exe,[StringComparison]::OrdinalIgnoreCase) -and $_.CommandLine -match '(?i)(?:^|[\s"])--guard(?:[\s"]|$)'
  })
  return $guards.Count
}
function Sample($p,[double]$elapsed,[string]$phase,[bool]$checkGuards){
  Assert-Own $p
  $guard=0;if($checkGuards){$guard=Guard-Count $p;if($guard -ne 0){throw 'Unexpected cursor recovery process despite system pointer prefs; aborting'}}
  $gdi=[CatCursorV18QaNative]::GetGuiResources($p.Handle,0)
  $user=[CatCursorV18QaNative]::GetGuiResources($p.Handle,1)
  [pscustomobject]@{phase=$phase;seconds=[Math]::Round($elapsed,4);private_mib=$p.PrivateMemorySize64/1MB;working_mib=$p.WorkingSet64/1MB;cpu_s=$p.TotalProcessorTime.TotalSeconds;threads=$p.Threads.Count;handles=$p.HandleCount;gdi=$gdi;user=$user;guard_count=$guard;control_ping_ms=[CatCursorV18QaNative]::PingControl([uint32]$p.Id);layer_bounds=[CatCursorV18QaNative]::DescribeVisibleLayers([uint32]$p.Id)}
}
function Stats([object[]]$r,[string]$field){
  if(!$r.Count){return $null}
  $values=@($r|ForEach-Object{[double]$_.$field}|Sort-Object)
  $duration=[double]$r[-1].seconds-[double]$r[0].seconds
  $weighted=0.0
  for($i=1;$i -lt $r.Count;$i++){
    $dt=[double]$r[$i].seconds-[double]$r[$i-1].seconds
    $weighted+=$dt*([double]$r[$i].$field+[double]$r[$i-1].$field)/2
  }
  [ordered]@{min=$values[0];mean=($values|Measure-Object -Average).Average;time_weighted_mean=if($duration -gt 0){$weighted/$duration}else{$null};max=$values[-1];first=$r[0].$field;last=$r[-1].$field}
}
function Summarize([object[]]$rows,[string]$phase,[string]$dir,$extra){
  if($rows.Count -lt 2){throw "Insufficient samples for $phase"}
  $rows|Export-Csv -LiteralPath (Join-Path $dir 'samples.csv') -NoTypeInformation -Encoding utf8
  foreach($r in $rows){$all.Add($r)}
  $wall=[double]$rows[-1].seconds-[double]$rows[0].seconds
  $cpu=[double]$rows[-1].cpu_s-[double]$rows[0].cpu_s
  $ping=@($rows|Where-Object {$_.control_ping_ms -ge 0}|ForEach-Object {[double]$_.control_ping_ms}|Sort-Object)
  $timeouts=@($rows|Where-Object {$_.control_ping_ms -eq -2}).Count
  $pingStats=[ordered]@{successful=$ping.Count;timeouts=$timeouts;not_open=@($rows|Where-Object {$_.control_ping_ms -eq -1}).Count;p95_ms=if($ping.Count){$ping[[Math]::Min($ping.Count-1,[int][Math]::Ceiling(.95*$ping.Count)-1)]}else{$null};max_ms=if($ping.Count){$ping[-1]}else{$null};notes='Owned unique non-layered control HWND, WM_NULL 500ms timeout, no input injection. Message-loop responsiveness only.'}
  $s=[ordered]@{phase=$phase;control_ping=$pingStats;exe_sha256=$actual;samples=$rows.Count;sampled_wall_seconds=$wall;cpu_one_core_pct=if($wall -gt 0 -and $cpu -ge 0){100*$cpu/$wall}else{$null};private_mib=(Stats $rows 'private_mib');working_mib=(Stats $rows 'working_mib');gdi=(Stats $rows 'gdi');user=(Stats $rows 'user');handles=(Stats $rows 'handles');threads=(Stats $rows 'threads');metadata=$extra}
  $summaries.Add([pscustomobject]$s)
  # Serialize explicit scalar properties. Avoid piping deserialized process
  # objects/Tee-Object expansion, which bloated historical PS5 QA summaries.
  ConvertTo-Json -InputObject $s -Depth 5 -Compress | Set-Content -LiteralPath (Join-Path $dir 'summary.json') -Encoding utf8
  Write-Host "$phase : private mean $($s.private_mib.time_weighted_mean) MiB, CPU(one core) $($s.cpu_one_core_pct)%, $($rows.Count) samples"
}
function Find-Pack([string]$dataRoot,[int]$coatId){
  $cacheDir=Join-Path $dataRoot ('CatCursorPure/'+$rev)
  if(!(Test-Path -LiteralPath $cacheDir)){return $null}
  foreach($file in @(Get-ChildItem -LiteralPath $cacheDir -File -Filter ("cat-"+$coatId+"-*.ccrp"))){
    try{
      $f=[IO.File]::OpenRead($file.FullName)
      try{$head=New-Object byte[] $headerBytes;$n=$f.Read($head,0,$headerBytes)}finally{$f.Dispose()}
      if($n -ne $headerBytes){continue}
      if(!$LegacyV081 -and [Text.Encoding]::ASCII.GetString($head,24,64) -ne $packDigest){continue}
      if([Text.Encoding]::ASCII.GetString($head,0,8) -ne $magic){continue}
      if([BitConverter]::ToUInt32($head,8) -ne $coatId -or [BitConverter]::ToUInt32($head,20) -ne $counts[$coatId]){continue}
      $scale=[BitConverter]::ToDouble($head,12)
      if([double]::IsNaN($scale) -or [double]::IsInfinity($scale) -or $scale -le 0){continue}
      $bits=[BitConverter]::ToUInt64($head,12)
      if($file.Name -ne ('cat-{0}-{1:x16}.ccrp' -f $coatId,$bits)){continue}
      return [ordered]@{name=$file.Name;path=$file.FullName;bytes=$file.Length;count=$counts[$coatId];scale=$scale;sha256=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
    }catch{continue}
  }
  return $null
}
function Wait-Pack($p,[string]$dataRoot,[int]$coatId){
  $sw=[Diagnostics.Stopwatch]::StartNew();$pack=$null
  while($sw.Elapsed.TotalSeconds -lt $BakeTimeoutSeconds){
    Assert-Own $p
    $pack=Find-Pack $dataRoot $coatId
    if($pack){break}
    Start-Sleep -Milliseconds 500
  }
  if(!$pack){throw "No committed exact $magic/$coatId/$($counts[$coatId]) pack within timeout; no ready claim"}
  $pack['bake_wait_seconds']=$sw.Elapsed.TotalSeconds
  return $pack
}
function Benchmark([string]$phase,[string]$arg,[string]$dataRoot,[double]$wait,[bool]$requireWarm){
  $dir=Join-Path $out $phase;New-Item -ItemType Directory $dir|Out-Null
  $env:LOCALAPPDATA=$dataRoot;New-Item -ItemType Directory $dataRoot -Force|Out-Null
  $p=$null;$rows=[Collections.Generic.List[object]]::new()
  try{
    $clock=[Diagnostics.Stopwatch]::StartNew();$p=Launch $dir $arg
    while($clock.Elapsed.TotalSeconds -lt $wait -and !$p.HasExited){
      try{$rows.Add((Sample $p $clock.Elapsed.TotalSeconds $phase $false))}catch{if(!$p.HasExited){throw}}
      Start-Sleep -Milliseconds 250
    }
    if(!$p.HasExited -and !$p.WaitForExit(5000)){throw "$phase benchmark timeout"}
    if($p.ExitCode -ne 0){throw "$phase benchmark exit $($p.ExitCode)"}
    $benchmarkFile=Join-Path $dir 'benchmark.txt'
    if(!(Test-Path -LiteralPath $benchmarkFile)){throw "$phase benchmark data missing"}
    $text=Get-Content -LiteralPath $benchmarkFile -Raw
    if($text -notmatch '(?m)^baked_state\s+([0-3])\b'){throw "$phase baked_state absent"}
    $state=[int]$Matches[1]
    if($phase -eq 'baked-cold' -and $state -notin @(1,2)){throw 'Cold bake not active or ready; no valid bake result'}
    if($requireWarm -and $state -ne 2){throw 'Warm benchmark did not actually open a ready exact pack'}
    if($phase -eq 'sleep-wake'){
      if($text -notmatch '(?m)^sleep_observed true\s*$'){throw 'Did not observe real deep-sleep and wake'}
      if($text -notmatch '(?m)^wake_first_ms\s+([0-9.]+)\s*$'){throw 'Missing wake timing'}
      if($text -notmatch '(?m)^deep_cache_max_bytes\s+([0-9]+)\s*$' -or [long]$Matches[1] -gt 8MB){throw 'Deep sleep cache budget exceeded or missing'}
      if($text -notmatch '(?m)^deep_cache_max_entries\s+([0-9]+)\s*$' -or [long]$Matches[1] -gt 128){throw 'Deep sleep entry budget exceeded or missing'}
    }
    if($phase -eq 'idle'){
      # v1.8 black rest-cycle sitting/waking differs intentionally from legacy
      # deep-sleep timing. Require the pinned new invariant, not the old count.
      if($text -notmatch '(?m)^rest_observed true\s*$'){throw 'v1.8 idle benchmark did not observe actual rest behavior'}
    }
    $after=@($rows.ToArray()|Where-Object {$_.seconds -ge 2})
    Summarize $after $phase $dir ([ordered]@{benchmark_text=$text;actual_baked_state=$state;benchmark_scope='production fixed black/default-size motion; preferences ignored by benchmark';controlled=$true})
  }finally{
    if($rows.Count -gt 0){$rows.ToArray()|Export-Csv -LiteralPath (Join-Path $dir 'all-startup-samples.csv') -NoTypeInformation -Encoding utf8}
    Stop-Owned $p $phase
  }
}
function Normal-Monitor{
  $phase='baked-ready-normal'
  $dir=Join-Path $out $phase;New-Item -ItemType Directory $dir|Out-Null
  $dataRoot=Join-Path $dir 'appdata';Write-Prefs $dataRoot $Coat $Size $true;$env:LOCALAPPDATA=$dataRoot
  # Copy one real committed v0.8.1 cache selected by the comparison harness
  # into an exclusive test profile. Never modify or touch the source file.
  $oldCopy=$null;$oldHash=$null;$oldStamp=$null
  if($OldCacheFrom){
    $oldSource=(Resolve-Path -LiteralPath $OldCacheFrom).Path
    $oldFile=Get-Item -LiteralPath $oldSource
    if($oldFile.Name -notmatch ('^cat-'+$Coat+'-[0-9a-f]{16}\.ccrp$')){throw 'Old-cache fixture coat/name mismatch'}
    $stream=[IO.File]::OpenRead($oldSource)
    try{$h=New-Object byte[] 24;if($stream.Read($h,0,24) -ne 24 -or [Text.Encoding]::ASCII.GetString($h,0,8) -ne 'CCRP0008' -or [BitConverter]::ToUInt32($h,8) -ne $Coat){throw 'Not a real v8 cache for selected coat'}}finally{$stream.Dispose()}
    $oldDir=Join-Path $dataRoot 'CatCursorPure/frame-cache-v8';New-Item -ItemType Directory -Force $oldDir|Out-Null
    $oldCopy=Join-Path $oldDir $oldFile.Name
    Copy-Item -LiteralPath $oldSource -Destination $oldCopy
    $oldHash=(Get-FileHash -LiteralPath $oldCopy -Algorithm SHA256).Hash.ToLowerInvariant()
    if($oldHash -ne (Get-FileHash -LiteralPath $oldSource -Algorithm SHA256).Hash.ToLowerInvariant()){throw 'v8 cache copy hash mismatch'}
    $oldDate=(Get-Item -LiteralPath $oldCopy).LastWriteTimeUtc; $oldStamp=$oldDate.ToString('o')
    [ordered]@{name=$oldFile.Name;sha256=$oldHash;copiedLastWriteTimeUtc=$oldStamp;copiedLastWriteTimeUtcTicks=$oldDate.Ticks.ToString([Globalization.CultureInfo]::InvariantCulture);source=$oldSource;scope='actual v0.8.1 pack copied into isolated candidate profile'}|ConvertTo-Json -Compress|Set-Content (Join-Path $dir 'old-v8-before.json')
  }
  $p=$null;$rows=[Collections.Generic.List[object]]::new()
  try{
    # Actual foreground desktop pet with independent background bake; start
    # stopwatch before launching, sample process (not isolated cache module).
    $coldDir=Join-Path $out 'normal-cold';New-Item -ItemType Directory $coldDir|Out-Null
    $coldRows=[Collections.Generic.List[object]]::new();$coldClock=[Diagnostics.Stopwatch]::StartNew()
    $p=Launch $dir ''
    $pack=$null
    try{
      do{
        Assert-Own $p
        $coldRows.Add((Sample $p $coldClock.Elapsed.TotalSeconds 'normal-cold' $false))
        $pack=Find-Pack $dataRoot $Coat
        if($pack){break}
        Start-Sleep -Milliseconds 250
      }while($coldClock.Elapsed.TotalSeconds -lt $BakeTimeoutSeconds)
      if(!$pack){throw "Actual app cold bake timed out for coat=$Coat size=$Size"}
      $pack['bake_wait_seconds']=$coldClock.Elapsed.TotalSeconds
      $coldRows.Add((Sample $p $coldClock.Elapsed.TotalSeconds 'normal-cold' $false))
      if((Guard-Count $p) -ne 0){throw 'Unexpected cursor guard during isolated normal bake'}
      Summarize ($coldRows.ToArray()) 'normal-cold' $coldDir ([ordered]@{coat=$Coat;skin=$keys[$Coat];size=$Size;pack_count=$pack.count;pack_scale=$pack.scale;pack_bytes=$pack.bytes;pack_sha256=$pack.sha256;cold_wall_seconds=$pack.bake_wait_seconds;clock='process launch through first valid final pack and SHA; 250ms sampling; includes startup/hash';scope='actual desktop pet, no injected input, process samples'})
    }finally{
      if($coldRows.Count -gt 0){$coldRows.ToArray()|Export-Csv -LiteralPath (Join-Path $coldDir 'all-samples.csv') -NoTypeInformation -Encoding utf8}
    }
    ConvertTo-Json -InputObject $pack -Depth 3 -Compress | Set-Content -LiteralPath (Join-Path $dir 'baked-pack.json') -Encoding utf8
    # Cold-only repeats measure the same actual commit endpoint, then exit.
    # They do not replace the original full post-bake monitor/restart test.
    if($ControlledPhase -eq 'normal-cold'){
      if($WaitColdProfile){
        # Cold wall was already measured at committed pack. Wait separately
        # for atomic profile publication before closing diagnostic process.
        $w=[Diagnostics.Stopwatch]::StartNew()
        while(@(Get-ChildItem -LiteralPath $dir -Filter 'cold-profile-*-coordinator.txt' -File).Count -eq 0 -and $w.Elapsed.TotalSeconds -lt 10){Assert-Own $p;Start-Sleep -Milliseconds 100}
        if(@(Get-ChildItem -LiteralPath $dir -Filter 'cold-profile-*-coordinator.txt' -File).Count -ne 1){throw 'Cold diagnostic coordinator profile absent/ambiguous'}
      }
      return
    }
    if($MotionProbeSeconds -gt 0){
      Write-Host "Optional motion observation ($MotionProbeSeconds s): move the cursor normally, then leave it still. No input is injected."
      $motionDir=Join-Path $out 'selected-coat-motion';New-Item -ItemType Directory $motionDir|Out-Null
      $motion=[Collections.Generic.List[object]]::new();$probeClock=[Diagnostics.Stopwatch]::StartNew()
      if((Guard-Count $p) -ne 0){throw 'Unexpected cursor recovery process before motion probe'}
      do{
        $motion.Add((Sample $p $probeClock.Elapsed.TotalSeconds 'selected-coat-motion' $false))
        Start-Sleep -Milliseconds 250
      }until($probeClock.Elapsed.TotalSeconds -ge $MotionProbeSeconds)
      $motion.Add((Sample $p $probeClock.Elapsed.TotalSeconds 'selected-coat-motion' $false))
      if((Guard-Count $p) -ne 0){throw 'Unexpected cursor recovery process after motion probe'}
      $distinct=@($motion|Where-Object {$_.layer_bounds}|Select-Object -ExpandProperty layer_bounds -Unique)
      Summarize ($motion.ToArray()) 'selected-coat-motion' $motionDir ([ordered]@{coat=$Coat;skin=$keys[$Coat];size=$Size;pack_count=$pack.count;visible_layer_states=$distinct.Count;placement_changed=($distinct.Count -gt 1);notes='Bounds of owned visible native layered HWNDs only. Not frame FPS or pixel/pose proof. No input injection; actual movement depends on operator.'})
    }
    # Keep the same production process through the baked-ready measured window.
    # User can leave cursor idle, or use desktop normally; note this in QA.
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $rows.Add((Sample $p $clock.Elapsed.TotalSeconds $phase $true))
    do {
      Start-Sleep -Seconds $SampleSeconds
      $rows.Add((Sample $p $clock.Elapsed.TotalSeconds $phase $true))
    } until($rows[-1].seconds-$rows[0].seconds -ge $MonitorSeconds)
    $r=$rows.ToArray()
    $stable=Stats $r 'private_mib'
    $same=Find-Pack $dataRoot $Coat
    if(!$same -or $same.sha256 -ne $pack.sha256){throw 'Measured pack missing/changed during monitor'}
    if($oldCopy){
      if(!(Test-Path -LiteralPath $oldCopy)){throw 'Real v8 cache was removed'}
      $afterHash=(Get-FileHash -LiteralPath $oldCopy -Algorithm SHA256).Hash.ToLowerInvariant()
      $afterStamp=(Get-Item -LiteralPath $oldCopy).LastWriteTimeUtc.ToString('o')
      [ordered]@{name=[IO.Path]::GetFileName($oldCopy);sha256=$afterHash;lastWriteTimeUtc=$afterStamp;unchanged=($afterHash -eq $oldHash -and $afterStamp -eq $oldStamp);coldV9Hash=$pack.sha256}|ConvertTo-Json -Compress|Set-Content (Join-Path $dir 'old-v8-after.json')
      if($afterHash -ne $oldHash -or $afterStamp -ne $oldStamp){throw 'Real v8 cache was overwritten/retouched'}
      if($pack.name -ne [IO.Path]::GetFileName($oldCopy)){throw 'Real legacy fixture and v9 pack target/scale differ'}
      if($pack.sha256 -eq $oldHash){throw 'v9 cache incorrectly reused old bytes'}
    }
    $complete=($r[-1].seconds-$r[0].seconds -ge $MonitorSeconds)
    if(!$complete){throw 'Requested monitor interval incomplete'}
    Summarize $r $phase $dir ([ordered]@{coat=$Coat;skin=$keys[$Coat];size=$Size;pack_sha256=$pack.sha256;pack_count=$pack.count;pack_scale=$pack.scale;requested_seconds=$MonitorSeconds;visible_layer_samples=@($r|Where-Object {$_.layer_bounds}).Count;distinct_layer_states=@($r|Where-Object {$_.layer_bounds}|Select-Object -ExpandProperty layer_bounds -Unique).Count;real_20min_sample_complete=($MonitorSeconds -ge 1200 -and $complete);private_mean_meets_25mib=($stable.time_weighted_mean -le 25);controlled=$false;notes='Actual normal app process, setting window closed, no input injection; movement/background load uncontrolled. Explicit physical visual tests still required.'})
  }finally{
    if($rows.Count -gt 0){$rows.ToArray()|Export-Csv -LiteralPath (Join-Path $dir 'all-measured-samples.csv') -NoTypeInformation -Encoding utf8}
    Stop-Owned $p $phase
  }
}
function Warm-Restart{
  $phase='baked-warm-normal-restart';$dir=Join-Path $out $phase
  New-Item -ItemType Directory $dir|Out-Null
  $dataRoot=Join-Path $out 'baked-ready-normal/appdata';$env:LOCALAPPDATA=$dataRoot
  $before=Find-Pack $dataRoot $Coat
  if(!$before){throw 'No existing committed exact pack for warm restart'}
  $stamp=(Get-Item -LiteralPath $before.path).LastWriteTimeUtc.ToString('o')
  $beforeRev=Join-Path $dataRoot ('CatCursorPure/'+$rev)
  $p=$null;$rows=[Collections.Generic.List[object]]::new();$firstVisibleMs=$null
  try{
    $clock=[Diagnostics.Stopwatch]::StartNew();$p=Launch $dir ''
    while($clock.Elapsed.TotalSeconds -lt $WarmRestartSeconds){
      $s=Sample $p $clock.Elapsed.TotalSeconds $phase $false
      $rows.Add($s)
      if($null -eq $firstVisibleMs -and $s.layer_bounds){$firstVisibleMs=$clock.Elapsed.TotalMilliseconds}
      # Old pack is already committed before process start. Revalidation may be
      # read-only; any staging file means accidental cold rebuild.
      if(@(Get-ChildItem -LiteralPath $beforeRev -File -Filter 'staging-*' -ErrorAction SilentlyContinue).Count -gt 0){throw 'Warm original app restart unexpectedly staged a new cache'}
      Start-Sleep -Milliseconds 100
    }
    if($null -eq $firstVisibleMs){throw 'No owned visible layered pet during warm restart'}
    if((Guard-Count $p) -ne 0){throw 'Unexpected cursor guard during warm restart'}
    $after=Find-Pack $dataRoot $Coat
    if(!$after -or $after.sha256 -ne $before.sha256 -or (Get-Item -LiteralPath $after.path).LastWriteTimeUtc.ToString('o') -ne $stamp){throw 'Warm restart rewrote cache'}
    Summarize @($rows.ToArray()|Where-Object {$_.seconds -ge 2}) $phase $dir ([ordered]@{skin=$keys[$Coat];size=$Size;pack_sha256=$after.sha256;unchanged=$true;first_visible_ms=$firstVisibleMs;scope='fresh process normal app, same pre-existing exact pack; 100ms poll granularity, not input-to-photon wake latency'})
  }finally{Stop-Owned $p $phase}
  if($OldCacheFrom){
    $old=Get-Content (Join-Path $out 'baked-ready-normal/old-v8-before.json') -Raw|ConvertFrom-Json
    $legacy=Join-Path $dataRoot ('CatCursorPure/frame-cache-v8/'+$old.name)
    if(!(Test-Path -LiteralPath $legacy)){throw 'v8 actual pack missing after warm restart'}
    if(!$old.copiedLastWriteTimeUtcTicks){throw 'Missing pre-restart v8 UTC tick evidence'}
    $hash=(Get-FileHash -LiteralPath $legacy -Algorithm SHA256).Hash.ToLowerInvariant()
    $stamp=(Get-Item -LiteralPath $legacy).LastWriteTimeUtc
    $unchanged=($hash -eq $old.sha256 -and $stamp.Ticks -eq [long]$old.copiedLastWriteTimeUtcTicks)
    [ordered]@{expectedSha256=$old.sha256;sha256=$hash;expectedTicks=[string]$old.copiedLastWriteTimeUtcTicks;actualTicks=$stamp.Ticks.ToString([Globalization.CultureInfo]::InvariantCulture);lastWriteTimeUtc=$stamp.ToString('o');unchanged=$unchanged}|ConvertTo-Json -Compress|Set-Content (Join-Path $dir 'old-v8-after-restart.json')
    if(!$unchanged){throw 'v8 actual pack changed after warm restart'}
  }
}

try{
  $os=Get-CimInstance -ClassName Win32_OperatingSystem
  $cpu=@(Get-CimInstance -ClassName Win32_Processor|ForEach-Object {$_.Name})
  $gpu=@(Get-CimInstance -ClassName Win32_VideoController|ForEach-Object{[pscustomobject]@{name=$_.Name;width=$_.CurrentHorizontalResolution;height=$_.CurrentVerticalResolution;hz=$_.CurrentRefreshRate}})
  ConvertTo-Json -InputObject ([ordered]@{exe_sha256=$actual;os=$os.Caption;build=$os.BuildNumber;cpu=$cpu;logical_processors=[Environment]::ProcessorCount;gpu=$gpu;coat=$Coat;size=$Size;cache_revision=$rev;sample_seconds=$SampleSeconds;monitor_seconds=$MonitorSeconds;motion_probe_seconds=$MotionProbeSeconds}) -Depth 4 -Compress | Set-Content -LiteralPath (Join-Path $out 'machine.json') -Encoding utf8
  if($ControlledPhase -in @('all','active60')){Benchmark 'active60' '--benchmark' (Join-Path $out 'active-appdata') 13 $false}
  if($ControlledPhase -in @('all','idle')){Benchmark 'idle' '--benchmark-idle' (Join-Path $out 'idle-appdata') 23 $false}
  if($ControlledPhase -eq 'all'){
    Benchmark 'sleep-wake' '--benchmark-sleep' (Join-Path $out 'sleep-appdata') 68 $false
    Benchmark 'baked-cold' '--benchmark-baked' (Join-Path $out 'cold-appdata') 13 $false
  }
  if($ControlledPhase -in @('all','baked-warm','warm-seed')){
    # Prepare an exact black/78 pack, or copy one measured from the same
    # executable on this runner. Every timed warm process is still fresh.
    $warmHome=Join-Path $out 'benchmark-warm-appdata';$warmDir=Join-Path $out 'benchmark-warm-prepare'
    New-Item -ItemType Directory $warmDir|Out-Null
    Write-Prefs $warmHome 0 78 $true;$env:LOCALAPPDATA=$warmHome
    if($WarmSeedPath){
      $seed=(Resolve-Path -LiteralPath $WarmSeedPath).Path
      $seedHash=(Get-FileHash -LiteralPath $seed -Algorithm SHA256).Hash.ToLowerInvariant()
      $seedTicks=(Get-Item -LiteralPath $seed).LastWriteTimeUtc.Ticks
      if($seedHash -ne $WarmSeedSha256.ToLowerInvariant()){throw 'Source warm seed SHA mismatch'}
      $dst=Join-Path $warmHome ('CatCursorPure/'+$rev)
      New-Item -ItemType Directory -Path $dst -Force|Out-Null
      Copy-Item -LiteralPath $seed -Destination (Join-Path $dst ([IO.Path]::GetFileName($seed)))
      $pack=Find-Pack $warmHome 0
      if(!$pack -or $pack.sha256 -ne $seedHash){throw 'Copied seed failed target/header/digest/SHA validation'}
      if((Get-FileHash -LiteralPath $seed -Algorithm SHA256).Hash.ToLowerInvariant() -ne $seedHash -or (Get-Item -LiteralPath $seed).LastWriteTimeUtc.Ticks -ne $seedTicks){throw 'Source warm seed changed during copy'}
      $pack['seedSource']=$seed;$pack['seedSha256']=$seedHash
    }else{
      $p=$null
      try{$p=Launch $warmDir ''; $pack=Wait-Pack $p $warmHome 0}
      finally{Stop-Owned $p 'warm-prepare'}
    }
    ConvertTo-Json -InputObject $pack -Depth 3 -Compress | Set-Content -LiteralPath (Join-Path $warmDir 'baked-pack.json') -Encoding utf8
    if($ControlledPhase -ne 'warm-seed'){
      $warmHash=(Get-FileHash -LiteralPath $pack.path -Algorithm SHA256).Hash.ToLowerInvariant()
      $warmTicks=(Get-Item -LiteralPath $pack.path).LastWriteTimeUtc.Ticks
      Benchmark 'baked-warm' '--benchmark-baked' $warmHome 13 $true
      $warmAfter=Find-Pack $warmHome 0
      if(!$warmAfter){throw 'Expected exact warm pack missing after benchmark'}
      $warmAfterTicks=(Get-Item -LiteralPath $warmAfter.path).LastWriteTimeUtc.Ticks
      $warmSame=($warmAfter.sha256 -eq $warmHash -and $warmAfterTicks -eq $warmTicks)
      [ordered]@{expectedSha256=$warmHash;sha256=$warmAfter.sha256;expectedTicks=[string]$warmTicks;actualTicks=[string]$warmAfterTicks;unchanged=$warmSame}|ConvertTo-Json -Compress|Set-Content (Join-Path $warmDir 'warm-cache-unchanged.json')
      if(!$warmSame){throw 'Controlled warm benchmark rewrote exact cache'}
    }
  }
  if($ControlledPhase -in @('all','normal-cold')){Normal-Monitor}
  if($ControlledPhase -eq 'all'){Warm-Restart}
}finally{
  $env:LOCALAPPDATA=$oldHome
  $all.ToArray()|Export-Csv -LiteralPath (Join-Path $out 'all-samples.csv') -NoTypeInformation -Encoding utf8
  ConvertTo-Json -InputObject ($summaries.ToArray()) -Depth 6 -Compress | Set-Content -LiteralPath (Join-Path $out 'summary.json') -Encoding utf8
  ConvertTo-Json -InputObject ($stops.ToArray()) -Depth 4 -Compress | Set-Content -LiteralPath (Join-Path $out 'cleanup.json') -Encoding utf8
}
Write-Host 'Finished measured runs: review summary and cleanup, no automatic release or visual certification.'
