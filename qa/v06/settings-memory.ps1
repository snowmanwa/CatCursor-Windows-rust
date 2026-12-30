[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$Exe,[Parameter(Mandatory=$true)][string]$OutDir,[int]$Cycles=10,[int]$Size=55,[int]$WarmTimeout=900,[switch]$AutoOpen,[string]$EnvironmentLabel='physical-user-supplied')
$ErrorActionPreference='Stop';$Exe=(Resolve-Path $Exe).Path;$OutDir=[IO.Path]::GetFullPath($OutDir);if(Test-Path $OutDir){throw 'Output exists'};if($Cycles -lt 3){throw 'At least 3 cycles; physical acceptance requires 10'};if($Size -notin @(55,78,116)){throw 'Invalid size'};New-Item -ItemType Directory $OutDir|Out-Null
$main='CatCursorRust.ModernSettings.v4';$panelClass='CatCursorRust.ModernSettings.Panel.v4'
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class CCQA {
 delegate bool E(IntPtr h,IntPtr p);
 [DllImport("user32.dll")]static extern bool EnumWindows(E e,IntPtr p);
 [DllImport("user32.dll")]static extern bool EnumChildWindows(IntPtr h,E e,IntPtr p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder b,int n);
 [DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
 [DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")]static extern bool IsWindow(IntPtr h);
 [StructLayout(LayoutKind.Sequential)]struct RECT{public int l,t,r,b;}
 [StructLayout(LayoutKind.Sequential)]struct PT{public int x,y;}
 [DllImport("user32.dll")]static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("user32.dll")]static extern IntPtr WindowFromPoint(PT p);
 [DllImport("user32.dll")]static extern int GetSystemMetrics(int index);
 [DllImport("user32.dll")]static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")]static extern void mouse_event(uint flags,uint dx,uint dy,uint data,UIntPtr extra);
 public static void ClickFirstTrayMenuItem(IntPtr h,uint pid){
  if(!Match(h,pid,"#32768")||!IsWindowVisible(h))throw new Exception("owned visible popup required");
  RECT r;if(!GetWindowRect(h,out r)||r.r-r.l<30||r.b-r.t<60)throw new Exception("invalid popup rect");
  var pt=new PT{x=r.l+Math.Min(50,(r.r-r.l)/2),y=r.t+Math.Max(7,GetSystemMetrics(15)/2+2)};
  if(WindowFromPoint(pt)!=h)throw new Exception("first menu row not visible in owned popup");
  if(!SetCursorPos(pt.x,pt.y)||WindowFromPoint(pt)!=h)throw new Exception("popup hit changed");
  // Only the disposable GitHub VM AutoOpen path calls this after PID/actual popup verification.
  mouse_event(2,0,0,0,UIntPtr.Zero);mouse_event(4,0,0,0,UIntPtr.Zero);
 }
 [DllImport("user32.dll",EntryPoint="GetWindowLongPtrW")]static extern IntPtr GetWindowLongPtr(IntPtr h,int n);
 [DllImport("user32.dll",SetLastError=true)]static extern bool PostMessage(IntPtr h,uint m,UIntPtr w,IntPtr l);
 [DllImport("user32.dll",SetLastError=true)]public static extern uint GetGuiResources(IntPtr process,uint flag);
 [DllImport("user32.dll")]public static extern uint GetDpiForWindow(IntPtr h);
 [StructLayout(LayoutKind.Sequential)]struct SI{public uint cb,mask;public int min,max;public uint page;public int pos,track;}
 [DllImport("user32.dll")]static extern bool GetScrollInfo(IntPtr h,int bar,ref SI s);
 static bool Match(IntPtr h,uint p,string cls){uint pid;GetWindowThreadProcessId(h,out pid);var b=new StringBuilder(256);GetClassName(h,b,b.Capacity);return pid==p&&b.ToString()==cls&&IsWindow(h);}
 public static IntPtr Find(uint pid,string cls,IntPtr parent){IntPtr got=IntPtr.Zero;E cb=(h,p)=>{if(Match(h,pid,cls)&&IsWindowVisible(h)){got=h;return false;}return true;};if(parent==IntPtr.Zero)EnumWindows(cb,IntPtr.Zero);else EnumChildWindows(parent,cb,IntPtr.Zero);return got;}
 public static IntPtr Control(uint pid){IntPtr got=IntPtr.Zero;E cb=(h,p)=>{if(Match(h,pid,"CatCursorRust.Native.v1")&&(GetWindowLongPtr(h,-20).ToInt64()&0x80000)==0){got=h;return false;}return true;};EnumWindows(cb,IntPtr.Zero);return got;}
 public static void TrayMenu(IntPtr h,uint pid){if(!Match(h,pid,"CatCursorRust.Native.v1")||!PostMessage(h,0x8001,(UIntPtr)1,(IntPtr)0x205))throw new Exception("native tray menu could not be requested");}
 public static void Send(IntPtr h,uint pid,string cls,uint m,uint w){if(!Match(h,pid,cls)||!PostMessage(h,m,(UIntPtr)w,IntPtr.Zero))throw new Exception("target window/message failed");}
 public static int[] Scroll(IntPtr h){var s=new SI();s.cb=(uint)Marshal.SizeOf(s);s.mask=7;if(!GetScrollInfo(h,1,ref s))throw new Exception("scroll info unavailable");return new int[]{s.pos,Math.Max(s.min,s.max-(int)s.page+1)};}
}
'@
$old=$env:LOCALAPPDATA;$env:LOCALAPPDATA=Join-Path $OutDir 'isolated-appdata';$prefs=Join-Path $env:LOCALAPPDATA 'CatCursorPure';New-Item -ItemType Directory $prefs|Out-Null
@('black',"$Size",'1','fps=60','sounds=0','opacity=100','pointer=1','baked=1','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0')|Set-Content -Encoding ascii (Join-Path $prefs 'preferences.txt')
[ordered]@{timestamp=(Get-Date -Format o);exe_sha256=(Get-FileHash $Exe -Algorithm SHA256).Hash;os=(Get-CimInstance Win32_OperatingSystem|Select-Object Caption,Version,BuildNumber);cpu=(Get-CimInstance Win32_Processor|Select-Object Name,NumberOfCores,NumberOfLogicalProcessors);gpu=(Get-CimInstance Win32_VideoController|Select-Object Name,DriverVersion,CurrentHorizontalResolution,CurrentVerticalResolution,CurrentRefreshRate);environment=$EnvironmentLabel;size=$Size;cycles=$Cycles;auto_open=$AutoOpen.IsPresent}|ConvertTo-Json -Depth 6|Set-Content (Join-Path $OutDir 'machine.json')
$rows=[Collections.Generic.List[object]]::new();$scrolls=[Collections.Generic.List[object]]::new();$p=$null
function CheckProc{$p.Refresh();if($p.HasExited){throw "Owned test process exited: $($p.ExitCode)"}}
function Sample([string]$phase,[int]$cycle,[int]$seconds){$sw=[Diagnostics.Stopwatch]::StartNew();while($sw.Elapsed.TotalSeconds -lt $seconds){CheckProc;$h=[CCQA]::Find([uint32]$p.Id,$main,[IntPtr]::Zero);$g=[CCQA]::GetGuiResources($p.Handle,0);$u=[CCQA]::GetGuiResources($p.Handle,1);if($g -eq 0 -or $u -eq 0){throw 'GDI/USER measurement unavailable'};$rows.Add([pscustomobject]@{utc=(Get-Date).ToUniversalTime().ToString('o');cycle=$cycle;phase=$phase;phase_s=$sw.Elapsed.TotalSeconds;pid=$p.Id;dialog=($h -ne [IntPtr]::Zero);private_mib=$p.PrivateMemorySize64/1MB;working_mib=$p.WorkingSet64/1MB;cpu_s=$p.TotalProcessorTime.TotalSeconds;gdi=$g;user=$u;handles=$p.HandleCount;threads=$p.Threads.Count});Start-Sleep -Milliseconds 250}}
function WaitWindow([bool]$open){$sw=[Diagnostics.Stopwatch]::StartNew();do{CheckProc;$h=[CCQA]::Find([uint32]$p.Id,$main,[IntPtr]::Zero);if(($h -ne [IntPtr]::Zero) -eq $open){return $h};Start-Sleep -Milliseconds 150}while($sw.Elapsed.TotalSeconds -lt 60);throw 'Expected actual modern settings HWND not reached'}
function OpenAuto {
 Add-Type -AssemblyName UIAutomationClient;Add-Type -AssemblyName UIAutomationTypes
 $control=[CCQA]::Control([uint32]$p.Id);if($control -eq [IntPtr]::Zero){throw 'Native control HWND missing'};[CCQA]::TrayMenu($control,[uint32]$p.Id)
 $timer=[Diagnostics.Stopwatch]::StartNew();$menu=[IntPtr]::Zero;while($timer.Elapsed.TotalSeconds -lt 5){$menu=[CCQA]::Find([uint32]$p.Id,'#32768',[IntPtr]::Zero);if($menu -ne [IntPtr]::Zero){break};Start-Sleep -Milliseconds 100};if($menu -eq [IntPtr]::Zero){throw 'Actual tray popup not visible, cannot certify automatic UI opening'}
 $item=$null;try{$root=[System.Windows.Automation.AutomationElement]::FromHandle($menu);$cond=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,'Settings…');$item=$root.FindFirst([System.Windows.Automation.TreeScope]::Descendants,$cond)}catch{Write-Host 'UIA menu provider unavailable'}
 if($null -ne $item){$invoke=$item.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern);$invoke.Invoke()}else{Write-Host 'UIA item unavailable; verified popup first native row is Settings (source App::menu ID1)';[CCQA]::ClickFirstTrayMenuItem($menu,[uint32]$p.Id)}
}
try{
 $p=Start-Process -FilePath $Exe -WorkingDirectory $OutDir -PassThru
 Write-Host 'Keep cursor on primary monitor; close other CatCursor instances beforehand. Waiting for isolated true bake.'
 $sw=[Diagnostics.Stopwatch]::StartNew();$file=$null;while($sw.Elapsed.TotalSeconds -lt $WarmTimeout){CheckProc;$d=Join-Path $prefs 'frame-cache-v6';if(Test-Path $d){$file=Get-ChildItem $d -File -Filter 'cat-0-*.ccrp'|Select-Object -First 1;if($file){break}};Start-Sleep -Seconds 1};if(!$file){throw 'Warm bake did not complete'}
 $fh=[IO.File]::OpenRead($file.FullName);try{$b=New-Object byte[] 24;$n=$fh.Read($b,0,24)}finally{$fh.Dispose()};if($n -ne 24 -or [Text.Encoding]::ASCII.GetString($b,0,8) -ne 'CCRP0006' -or [BitConverter]::ToUInt32($b,8) -ne 0 -or [BitConverter]::ToUInt32($b,20) -ne 1698){throw 'Unexpected pack header'}
 [ordered]@{file=$file.Name;size=$file.Length;sha256=(Get-FileHash $file.FullName -Algorithm SHA256).Hash;scale=[BitConverter]::ToDouble($b,12)}|ConvertTo-Json|Set-Content (Join-Path $OutDir 'baked-pack.json');Start-Sleep -Seconds 3
 for($i=1;$i -le $Cycles;$i++){
  $null=WaitWindow $false;Sample 'before_closed' $i 5
  if($AutoOpen){OpenAuto}else{Write-Host "Cycle $i/$Cycles : open Settings from this test app's tray menu now."};$h=WaitWindow $true;$panel=[CCQA]::Find([uint32]$p.Id,$panelClass,$h);if($panel -eq [IntPtr]::Zero){throw 'Actual modern scroll panel missing'}
  Sample 'open_static' $i 5;$initial=[CCQA]::Scroll($panel);if($initial[1] -le 0){throw 'No scrollable range at this geometry; resize smaller, rerun'}
  for($j=0;$j -lt 3;$j++){
   [CCQA]::Send($panel,[uint32]$p.Id,$panelClass,0x115,7);Start-Sleep -Milliseconds 300;$bottom=[CCQA]::Scroll($panel);if($bottom[0] -ne $bottom[1]){throw 'Bottom scroll not reached'};Sample 'open_bottom' $i 2
   [CCQA]::Send($panel,[uint32]$p.Id,$panelClass,0x115,6);Start-Sleep -Milliseconds 300;$top=[CCQA]::Scroll($panel);if($top[0] -ne 0){throw 'Top scroll not reached'};Sample 'open_top' $i 2
   $scrolls.Add([pscustomobject]@{cycle=$i;iteration=$j;bottom=$bottom[0];max=$bottom[1];top=$top[0];dpi=[CCQA]::GetDpiForWindow($h)})
  }
  [CCQA]::Send($h,[uint32]$p.Id,$main,0x10,0);$null=WaitWindow $false;Sample 'after_close' $i 10
 }
 $ctrl=[CCQA]::Control([uint32]$p.Id);if($ctrl -eq [IntPtr]::Zero){throw 'Native control missing on exit'};[CCQA]::Send($ctrl,[uint32]$p.Id,'CatCursorRust.Native.v1',0x10,0);if(!$p.WaitForExit(15000)){throw 'Did not exit after verified owned control close'};if($p.ExitCode -ne 0){throw 'App exit failed'}
}finally{$env:LOCALAPPDATA=$old;$rows.ToArray()|Export-Csv (Join-Path $OutDir 'settings-memory.csv') -NoTypeInformation;$scrolls.ToArray()|Export-Csv (Join-Path $OutDir 'scroll-proof.csv') -NoTypeInformation;if($p -and !$p.HasExited){Write-Warning 'Owned test process remains; exit via tray. Do not force-kill installed instances.'}}
$rows|Group-Object phase|ForEach-Object{[pscustomobject]@{phase=$_.Name;samples=$_.Count;mean_private=($_.Group|Measure-Object private_mib -Average).Average;peak_private=($_.Group|Measure-Object private_mib -Maximum).Maximum;gdi_peak=($_.Group|Measure-Object gdi -Maximum).Maximum;user_peak=($_.Group|Measure-Object user -Maximum).Maximum}}|ConvertTo-Json|Tee-Object -FilePath (Join-Path $OutDir 'settings-summary.json')
