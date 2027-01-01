# Optional physical Windows CPU measurement; run while hovering a real Busy
# cursor in physical-probe.ps1. Does not change software/system settings.
param(
 [switch]$CompileOnly,
 [ValidateSet('system','theme','system-busy','theme-busy','system-background','theme-background')][string]$Label='system-busy',
 [int]$AppPid=0,
 [ValidateRange(30,3600)][int]$Seconds=60,
 [ValidateRange(3,30)][int]$Warmup=5,
 [int]$ProbePid=0,
 [string]$Out=(Join-Path $PSScriptRoot 'physical-cursor-proof')
)
$ErrorActionPreference='Stop'
if($env:OS -ne 'Windows_NT'){throw 'Run on a Windows desktop.'}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.ComponentModel;
public static class CursorCpuNative {
 [StructLayout(LayoutKind.Sequential)] public struct FT { public uint lo,hi;public long Ticks { get {return ((long)hi<<32)|lo;} } }
 [DllImport("kernel32.dll",SetLastError=true)] static extern IntPtr OpenProcess(uint access,bool inherit,int pid);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool GetProcessTimes(IntPtr h,out FT create,out FT exit,out FT kernel,out FT user);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
 public static long[] Read(int pid){
  IntPtr h=OpenProcess(0x1000,false,pid);
  if(h==IntPtr.Zero)throw new Win32Exception(Marshal.GetLastWin32Error());
  try{FT c,e,k,u;if(!GetProcessTimes(h,out c,out e,out k,out u))throw new Win32Exception(Marshal.GetLastWin32Error());return new long[]{c.Ticks,k.Ticks,u.Ticks};}
  finally{CloseHandle(h);}
 }
}
'@
if($CompileOnly){Write-Host 'CPU helper C# compiled; no physical measurement';return}
New-Item -Path $Out -ItemType Directory -Force|Out-Null
$stamp=Get-Date -Format yyyyMMdd-HHmmss
$prefix=Join-Path $Out "$Label-$stamp"
$session=(Get-Process -Id $PID).SessionId
# Query only app/guard(s) and DWM in this session. Refuse ambiguity.
$apps=@(Get-CimInstance Win32_Process -Filter ("SessionId={0} AND (Name='ChasePaw.exe' OR Name='CatCursor-Rust.exe' OR Name='catcursor-rust.exe')" -f $session))
if($AppPid -eq 0){
 $ordinary=@($apps|Where-Object {$_.CommandLine -and $_.CommandLine -notmatch ' --(guard|update[-_]helper|updater|benchmark)(\s|$)'})
 if($ordinary.Count -ne 1){throw "Could not identify exactly one ChasePaw app. Give -AppPid (Task Manager Details). Candidates: $($apps.ProcessId -join ',')"}
 $AppPid=[int]$ordinary[0].ProcessId
}
$app=Get-Process -Id $AppPid
if($app.SessionId -ne $session){throw 'App is not in this interactive Windows session.'}
Write-Host "Measurement: $Label | app $AppPid | $Seconds seconds"
Write-Host "Move the mouse into the probe window center and keep it still. Leave settings closed. Starts after $Warmup seconds."
Start-Sleep -Seconds $Warmup
# Let the theme's recovery guard exist before snapshot. No process is launched.
$children=@(Get-CimInstance Win32_Process -Filter ("SessionId={0} AND ParentProcessId={1}" -f $session,$AppPid))
$targets=@([pscustomobject]@{Kind='app';Id=$AppPid})
foreach($child in $children){if($child.CommandLine -match ' --guard(\s|$)'){$targets+= [pscustomobject]@{Kind='guard';Id=[int]$child.ProcessId}}}
foreach($p in @(Get-Process -Name dwm -ErrorAction SilentlyContinue|Where-Object SessionId -eq $session)){$targets+=[pscustomobject]@{Kind='desktop-dwm';Id=$p.Id}}
if($ProbePid -gt 0){$targets+= [pscustomobject]@{Kind='physical-probe';Id=$ProbePid}}
$targets+=[pscustomobject]@{Kind='measurement-helper';Id=$PID}
$targets=@($targets|Sort-Object Id -Unique)
$rows=New-Object 'System.Collections.Generic.List[object]'
$clock=[System.Diagnostics.Stopwatch]::StartNew()
for($i=0;$i -le $Seconds;$i++){
 if($i -gt 0){$delay=[Math]::Ceiling($i*1000-$clock.Elapsed.TotalMilliseconds);if($delay -gt 0){Start-Sleep -Milliseconds $delay}}
 foreach($t in $targets){
  try{
   $cpu=[CursorCpuNative]::Read($t.Id);$p=Get-Process -Id $t.Id
   $rows.Add([pscustomobject]@{Label=$Label;Kind=$t.Kind;Pid=$t.Id;Sample=$i;ElapsedSeconds=$clock.Elapsed.TotalSeconds;CreatedTicks=$cpu[0];KernelTicks=$cpu[1];UserTicks=$cpu[2];PrivateBytes=$p.PrivateMemorySize64;WorkingBytes=$p.WorkingSet64;Handles=$p.HandleCount;Threads=$p.Threads.Count;Error=''})|Out-Null
  }catch{
   $rows.Add([pscustomobject]@{Label=$Label;Kind=$t.Kind;Pid=$t.Id;Sample=$i;ElapsedSeconds=$clock.Elapsed.TotalSeconds;CreatedTicks=$null;KernelTicks=$null;UserTicks=$null;PrivateBytes=$null;WorkingBytes=$null;Handles=$null;Threads=$null;Error=$_.Exception.Message})|Out-Null
  }
 }
}
$rows|Export-Csv -NoTypeInformation -Encoding UTF8 "$prefix-raw.csv"
$logical=[Environment]::ProcessorCount
$summary=foreach($g in ($rows|Group-Object Kind,Pid)){
 $good=@($g.Group|Where-Object {-not $_.Error})
 $first=$good|Select-Object -First 1;$last=$good|Select-Object -Last 1
 $valid=$good.Count -eq ($Seconds+1) -and $first -and $last -and $first.CreatedTicks -eq $last.CreatedTicks -and $last.ElapsedSeconds -gt $first.ElapsedSeconds
 $elapsed=$null;$cpu=$null;$single=$null;$machine=$null;$meanPrivate=$null;$peakPrivate=$null;$meanWorking=$null
 if($valid){
  $elapsed=$last.ElapsedSeconds-$first.ElapsedSeconds
  $cpu=(($last.KernelTicks-$first.KernelTicks)+($last.UserTicks-$first.UserTicks))/10000000.0
  $single=100*$cpu/$elapsed;$machine=$single/$logical
  $meanPrivate=($good.PrivateBytes|Measure-Object -Average).Average/1MB
  $peakPrivate=($good.PrivateBytes|Measure-Object -Maximum).Maximum/1MB
  $meanWorking=($good.WorkingBytes|Measure-Object -Average).Average/1MB
 }
 [pscustomobject]@{Kind=$g.Group[0].Kind;Pid=$g.Group[0].Pid;Valid=$valid;Samples=$good.Count;Seconds=$elapsed;CpuSeconds=$cpu;CpuPercentSingleCore=$single;CpuPercentEntireMachine=$machine;PrivateAverageMiB=$meanPrivate;PrivatePeakMiB=$peakPrivate;WorkingAverageMiB=$meanWorking;ErrorSamples=@($g.Group|Where-Object Error).Count}
}
$envInfo=[pscustomobject]@{Label=$Label;LogicalProcessors=$logical;OS=[Environment]::OSVersion.VersionString;Architecture=$env:PROCESSOR_ARCHITECTURE;ComputerType=$env:PROCESSOR_IDENTIFIER;WarmupSeconds=$Warmup;TargetSeconds=$Seconds;DwmInSameSession=$true;ScreenRecordingDuringCpu="operator must perform timing capture separately";Result=@($summary)}
$envInfo|ConvertTo-Json -Depth 8|Set-Content -Encoding UTF8 "$prefix-summary.json"
$summary|Format-Table -AutoSize
if(-not @($summary|Where-Object Kind -eq 'app'|Where-Object Valid).Count){throw "App samples incomplete; inspect $prefix-raw.csv"}
Write-Host "Saved $prefix-raw.csv and $prefix-summary.json. Repeat mirrored ABBA (system/theme/theme/system)."
