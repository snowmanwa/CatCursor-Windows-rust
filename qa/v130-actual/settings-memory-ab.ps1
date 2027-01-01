[CmdletBinding()]
param([Parameter(Mandatory)][string]$Candidate,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop'
Add-Type -Path @((Join-Path $PSScriptRoot 'native-control.cs'),(Join-Path $PSScriptRoot 'settings-live.cs'))
. (Join-Path $PSScriptRoot 'common.ps1')
if((Confirm-Arch) -ne 'x64'){throw 'x64 matched host only'}
$null=New-Item -ItemType Directory -Path $OutDir -Force
$root=(Resolve-Path -LiteralPath $OutDir).Path
$exe=(Resolve-Path -LiteralPath $Candidate).Path
if((Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne '26724e7e57b77a730d9181142ac3c2739b3c20214da52042216ef0fd9b9039ce'){throw 'wrong exact v1.3 candidate bytes'}
$old=Get-OldReleaseFile (Join-Path $root 'old') exe x64
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Globalization;
public sealed class CPSettingsSampler : IDisposable {
 [DllImport("user32.dll")] static extern uint GetGuiResources(IntPtr p,uint kind);
 readonly Process p; readonly Thread worker; readonly StreamWriter file; readonly Stopwatch clock=Stopwatch.StartNew(); readonly object gate=new object();
 volatile bool stopped; string state="startup"; int cycle; Exception error;
 public CPSettingsSampler(int pid,string path){
  p=Process.GetProcessById(pid);file=new StreamWriter(path);file.AutoFlush=true;file.WriteLine("elapsed_ms,cycle,stage,private_bytes,working_set_bytes,peak_ws_bytes,gdi,user,handles,threads,cpu_ms");
  worker=new Thread(Run);worker.IsBackground=true;worker.Start();
 }
 public void Stage(int cycle,string stage){lock(gate){this.cycle=cycle;this.state=stage;}}
 void Run(){try{while(!stopped){
  int c;string s;lock(gate){c=cycle;s=state;}
  p.Refresh();if(p.HasExited)break;
  file.WriteLine(String.Format(CultureInfo.InvariantCulture,"{0},{1},{2},{3},{4},{5},{6},{7},{8},{9},{10:F3}",clock.ElapsedMilliseconds,c,s,p.PrivateMemorySize64,p.WorkingSet64,p.PeakWorkingSet64,GetGuiResources(p.Handle,0),GetGuiResources(p.Handle,1),p.HandleCount,p.Threads.Count,p.TotalProcessorTime.TotalMilliseconds));
  Thread.Sleep(200);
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
 $guard=@(Children-Guard $p $exe);if($guard.Count -ne 0){throw 'theme OFF unexpectedly has child/guard'}
 $r=Own-Resources $p $exe;$p.Refresh()
 Record ([ordered]@{build=$script:label;cycle=$cycle;stage=$stage;duration_s=$seconds;dpi=$dpi;foreground=$fg;hwnd=$h.ToInt64();working_set_mib=$p.WorkingSet64/1MB;peak_ws_mib=$p.PeakWorkingSet64/1MB;values=$r})
}
$save=$env:LOCALAPPDATA;$p=$null;$sam=$null
try{
 $system=Get-CimInstance Win32_OperatingSystem;$cpu=Get-CimInstance Win32_Processor
 Record ([ordered]@{stage='host';host=$env:RUNNER_NAME;OS=$system.Caption;OS_version=$system.Version;arch=(Confirm-Arch);cpu=@($cpu|Select-Object Name,NumberOfCores,NumberOfLogicalProcessors);profile='black 78 DIP System pointer 60FPS sounds=0 alpha=100 baked=0 updates=0 autoquiet=0 enhanced=0 cat theme=0; ordinary app no benchmark; no synthetic mouse'})
 $initial=Snap-Roles;$reg=Registry-Snapshot
 foreach($variant in @(@{label='v1.2.0';exe=$old.file;sha=$old.sha256;source=$old.source},@{label='v1.3.0-b91';exe=$exe;sha='26724e7e57b77a730d9181142ac3c2739b3c20214da52042216ef0fd9b9039ce';source='b91b2ebe83d32056569468895e85e57ad5a52751'})){
  $script:label=$variant.label;$path=$variant.exe;$isOld=$variant.label -eq 'v1.2.0';$profile=New-Profile $root ($variant.label+'-profile') 1 $false
  $profileHash=(Get-FileHash -LiteralPath $profile.prefs -Algorithm SHA256).Hash
  Record @{build=$script:label;stage='exact-artifact';source=$variant.source;sha256=$variant.sha;bytes=(Get-Item $path).Length;identical_initial_preferences_sha=$profileHash}
  $p=Start-Owned $path $profile;$sam=[CPSettingsSampler]::new($p.Id,(Join-Path $root ($variant.label+'.csv')))
  if(!(Wait-Control $p $path)){throw 'normal app owner HWND unavailable'}
  Stay $p $path $sam 0 'cold_closed_baseline' 10 $false
  foreach($cycle in 1..3){
   $sam.Stage($cycle,'opening_tray_settings')
   try{$ui=Invoke-MenuSettings $p $path $isOld}catch{Record @{build=$script:label;cycle=$cycle;stage='UNTESTED_HOSTED_TRAY';error=$_.Exception.Message};throw}
   if($ui -ne 'modern'){throw 'actual modern settings unavailable (legacy fallback is not equivalent)'}
   [void](Assert-Ui $p $path $true)
   if(!$isOld){
     $z=[V130LiveSettings]::Control($p,$path,2190);if(!$z.Visible -or $z.Name -notmatch ': Selected$'){throw 'appearance tab not active'}
   }
   Stay $p $path $sam $cycle 'appearance_settle' 5 $true
   Stay $p $path $sam $cycle 'appearance' 5 $true
   if(!$isOld){
    $sam.Stage($cycle,'pointer_first_grid')
    [void][V130LiveSettings]::Click($p,$path,2191)
    [void][V130LiveSettings]::Click($p,$path,2202)
    [void][V130LiveSettings]::Click($p,$path,2222)
    $controls=@([V130LiveSettings]::Controls($p,$path,[int[]](2200..2216)))
    if($controls.Count -ne 17 -or @($controls|Where-Object {-not $_.Visible}).Count -ne 0){throw '17 actual visible role controls unavailable'}
    [V130LiveSettings]::ScrollCommand($p,$path,7);Start-Sleep -Milliseconds 350
    [V130LiveSettings]::ScrollCommand($p,$path,6)
    Stay $p $path $sam $cycle 'pointer_settle' 5 $true
    Stay $p $path $sam $cycle 'pointer_busy_64' 5 $true
    $sam.Stage($cycle,'performance_switch')
    [void][V130LiveSettings]::Click($p,$path,2193)
    Stay $p $path $sam $cycle 'performance_settle' 5 $true
    Stay $p $path $sam $cycle 'performance' 5 $true
   }else{
    $sam.Stage($cycle,'old_scroll')
    [V130LiveSettings]::ScrollCommand($p,$path,7);Start-Sleep -Milliseconds 350
    [V130LiveSettings]::ScrollCommand($p,$path,6)
    # v1.2 single page; no artificial Pointer or Performance equivalents.
    Stay $p $path $sam $cycle 'old_single_page_matched_wait' 20 $true
   }
   $sam.Stage($cycle,'closing')
   [V130LiveSettings]::Close($p,$path)
   $sw=[Diagnostics.Stopwatch]::StartNew()
   while([V130LiveSettings]::Root($p,$path) -ne [IntPtr]::Zero){if($sw.Elapsed.TotalSeconds -gt 10){throw 'real close timed out'};Start-Sleep -Milliseconds 100}
   Stay $p $path $sam $cycle 'closed_0_to_15s' 15 $false
   Stay $p $path $sam $cycle 'closed_15_to_30s' 15 $false
   if(!(Scheme-Same $initial (Snap-Roles))){throw 'global cursor unexpectedly changed'}
   if((Read-Prefs $profile).enabled){throw 'theme unexpectedly enabled'}
  }
  $sam.Dispose();$sam=$null
  if(![V120ThemeControl]::Close($p,$path)){throw 'actual app did not exit normally'}
  Record @{build=$script:label;stage='exit';code=$p.ExitCode}
  $p=$null
  Start-Sleep -Seconds 2
 }
 $after=Registry-Snapshot
 if(!(Scheme-Same $initial (Snap-Roles)) -or $after.sha256 -ne $reg.sha256){throw 'global scheme/registry changed'}
 Record @{stage='PASS';physical_windows_tested=$false;comparison='one x64 hosted runner sequential AB, 3 real repeated settings cycles within each process; no bake; old tabs N/A'
  global_cursor_unchanged=$true}
}finally{
 if($sam){$sam.Dispose()}
 if($p -and !$p.HasExited){[V120ThemeControl]::Verify($p,$path);[void][V120ThemeControl]::Close($p,$path);if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(10000)}}
 $env:LOCALAPPDATA=$save
 $records|ConvertTo-Json -Depth 12|Set-Content (Join-Path $root 'stages.json')
}