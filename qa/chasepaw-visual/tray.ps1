# Disposable hosted runner only. Starts real candidate with isolated preferences
# and captures the actual native popup, never the real user's desktop.
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$Out)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true'){throw 'Tray visual QA requires a disposable GitHub Actions desktop'}
$Exe=(Resolve-Path $Exe).Path
New-Item -Force -ItemType Directory $Out|Out-Null
$Out=(Resolve-Path $Out).Path
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Text;
using System.Runtime.InteropServices;
using System.Collections.Generic;
public static class ChasePawTrayQaNative {
 [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
 [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X,Y; public POINT(int x,int y){X=x;Y=y;} }
 [StructLayout(LayoutKind.Sequential)] public struct IconIdentifier { public uint Size; public IntPtr Window; public uint Id; public Guid Guid; }
 public delegate bool EnumCb(IntPtr w,IntPtr l);
 [DllImport("user32.dll")] public static extern bool EnumWindows(EnumCb f,IntPtr l);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w,out uint pid);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetClassNameW(IntPtr w,StringBuilder s,int cap);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr w,StringBuilder s,int cap);
 [DllImport("user32.dll")] public static extern IntPtr GetWindowLongPtrW(IntPtr w,int n);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w,out RECT r);
 [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls,string title);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w,uint msg,UIntPtr a,IntPtr b);
 [DllImport("dwmapi.dll")] public static extern int DwmFlush();
 [DllImport("shell32.dll")] public static extern int Shell_NotifyIconGetRect(ref IconIdentifier id,out RECT r);
 [DllImport("user32.dll",CharSet=CharSet.Unicode,SetLastError=true)] public static extern IntPtr SendMessageTimeoutW(IntPtr w,uint msg,UIntPtr a,IntPtr b,uint flags,uint ms,out UIntPtr result);
 [DllImport("user32.dll")] public static extern int GetMenuItemCount(IntPtr menu);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetMenuStringW(IntPtr menu,uint pos,StringBuilder text,int len,uint flags);
 public static string Class(IntPtr w){var s=new StringBuilder(128);GetClassNameW(w,s,s.Capacity);return s.ToString();}
 public static string Title(IntPtr w){var s=new StringBuilder(512);GetWindowTextW(w,s,s.Capacity);return s.ToString();}
 public static IntPtr[] List(uint pid){var list=new List<IntPtr>();EnumWindows((w,l)=>{uint p;GetWindowThreadProcessId(w,out p);if(p==pid)list.Add(w);return true;},IntPtr.Zero);return list.ToArray();}
 // Best-effort diagnostic, not a security or production dependency. Native
 // HMENU unit test is mandatory even if a popup cannot expose its handle.
 public static string[] MenuText(IntPtr window){UIntPtr u;
  if(SendMessageTimeoutW(window,0x01e1,UIntPtr.Zero,IntPtr.Zero,2,750,out u)==IntPtr.Zero || u==UIntPtr.Zero)return new string[0];
  var h=new IntPtr(unchecked((long)u.ToUInt64()));int n=GetMenuItemCount(h);if(n<0 || n>64)return new string[0];
  var list=new List<string>();for(uint i=0;i<(uint)n;i++){var s=new StringBuilder(512);GetMenuStringW(h,i,s,s.Capacity,0x400);if(s.Length>0)list.Add(s.ToString());}return list.ToArray();
 }
}
'@
function NativeCapture([IntPtr]$w,[string]$path){
 $r=[ChasePawTrayQaNative+RECT]::new()
 if(![ChasePawTrayQaNative]::GetWindowRect($w,[ref]$r)){throw 'GetWindowRect native menu'}
 $x=$r.L+4;$y=$r.T+4;$width=$r.R-$r.L-8;$height=$r.B-$r.T-8
 if($width -lt 80 -or $height -lt 80 -or $width -gt 2000 -or $height -gt 2000){throw 'unexpected native popup dimensions'}
 for($j=$y;$j -lt $y+$height;$j+=16){for($i=$x;$i -lt $x+$width;$i+=16){
  $hit=[ChasePawTrayQaNative]::WindowFromPoint([ChasePawTrayQaNative+POINT]::new($i,$j))
  if($hit -ne $w){throw "native popup occluded at $i,$j"}
 }}
 [void][ChasePawTrayQaNative]::DwmFlush()
 $bmp=[System.Drawing.Bitmap]::new($width,$height);$g=[System.Drawing.Graphics]::FromImage($bmp)
 try{$g.CopyFromScreen($x,$y,0,0,$bmp.Size,[System.Drawing.CopyPixelOperation]::SourceCopy)
  $colors=[Collections.Generic.HashSet[int]]::new()
  for($j=0;$j -lt $height;$j+=3){for($i=0;$i -lt $width;$i+=3){[void]$colors.Add($bmp.GetPixel($i,$j).ToArgb())}}
  if($colors.Count -lt 8){throw 'native popup screenshot blank'}
  $bmp.Save($path,[System.Drawing.Imaging.ImageFormat]::Png)
 }finally{$g.Dispose();$bmp.Dispose()}
}
$ico=[System.Drawing.Icon]::ExtractAssociatedIcon($Exe)
if($null -eq $ico){throw 'no associated executable icon'}
try{$b=$ico.ToBitmap();try{$b.Save((Join-Path $Out 'native-exe-icon.png'),[System.Drawing.Imaging.ImageFormat]::Png)}finally{$b.Dispose()}}finally{$ico.Dispose()}
if([ChasePawTrayQaNative]::FindWindowW('Shell_TrayWnd',$null) -eq [IntPtr]::Zero){
 'SKIP: Explorer notification-area shell unavailable. Native HMENU unit QA still required; real tray registration/visual popup unverified.'|Set-Content (Join-Path $Out 'tray-status.txt')
 Write-Warning (Get-Content (Join-Path $Out 'tray-status.txt'))
 exit 0
}
$oldLocal=$env:LOCALAPPDATA;$oldApp=$env:APPDATA
try{
 foreach($language in @('zh-Hans','en')){
  $isolated=Join-Path $Out "isolated-$language"
  $env:LOCALAPPDATA=Join-Path $isolated 'local';$env:APPDATA=Join-Path $isolated 'roaming'
  New-Item -Force -ItemType Directory $env:LOCALAPPDATA,$env:APPDATA|Out-Null
  $pref=Join-Path $env:LOCALAPPDATA 'CatCursorPure'
  New-Item -Force -ItemType Directory $pref|Out-Null
  @("black","55","0","fps=60","sounds=0","opacity=100","pointer=1","baked=0","updates=0","updates_schema=1","language=$language","rate=30","autoquiet=0")|Set-Content -Encoding ascii (Join-Path $pref 'preferences.txt')
  $p=Start-Process $Exe -WorkingDirectory $isolated -PassThru
  $control=[IntPtr]::Zero;$menu=[IntPtr]::Zero
  try{
   $deadline=[DateTime]::UtcNow.AddSeconds(30)
   do{
    if($p.HasExited){throw "real app exited before tray: $($p.ExitCode)"}
    $candidates=@([ChasePawTrayQaNative]::List([uint32]$p.Id)|Where-Object {
       ([ChasePawTrayQaNative]::Class($_) -match '^(CatCursorRust|ChasePaw)\.Native\.') -and (([ChasePawTrayQaNative]::GetWindowLongPtrW($_,-20).ToInt64() -band 0x80000) -eq 0)
    })
    if($candidates.Count -eq 1){$control=$candidates[0];break}
    Start-Sleep -Milliseconds 100
   }while([DateTime]::UtcNow -lt $deadline)
   if($control -eq [IntPtr]::Zero){throw 'real candidate control HWND not found'}
   $title=[ChasePawTrayQaNative]::Title($control)
   if($title -notmatch 'ChasePaw' -or $title -match 'CatCursor|PawCursor'){throw "old/incorrect host title $title"}
   Start-Sleep -Milliseconds 800
   $ident=[ChasePawTrayQaNative+IconIdentifier]::new();$ident.Size=[uint32][Runtime.InteropServices.Marshal]::SizeOf([type]'ChasePawTrayQaNative+IconIdentifier');$ident.Window=$control;$ident.Id=1
   $rect=[ChasePawTrayQaNative+RECT]::new();$trayHr=[ChasePawTrayQaNative]::Shell_NotifyIconGetRect([ref]$ident,[ref]$rect)
   "host=$title; shell icon rect HRESULT=$trayHr; rect=$($rect.L),$($rect.T),$($rect.R),$($rect.B)"|Set-Content (Join-Path $Out "tray-$language-native.txt")
   if(![ChasePawTrayQaNative]::PostMessageW($control,0x8001,[UIntPtr]1,[IntPtr]0x205)){throw 'posting real MSG_TRAY callback failed'}
   $deadline=[DateTime]::UtcNow.AddSeconds(10)
   do{
    if($p.HasExited){throw "real candidate exited during popup: $($p.ExitCode)"}
    $menus=@([ChasePawTrayQaNative]::List([uint32]$p.Id)|Where-Object {[ChasePawTrayQaNative]::Class($_) -eq '#32768' -and [ChasePawTrayQaNative]::IsWindowVisible($_)})
    if($menus.Count -eq 1){$menu=$menus[0];break}
    Start-Sleep -Milliseconds 80
   }while([DateTime]::UtcNow -lt $deadline)
   if($menu -eq [IntPtr]::Zero){throw 'real shell-triggered native popup did not appear'}
   NativeCapture $menu (Join-Path $Out "tray-$language.png")
   $labels=@([ChasePawTrayQaNative]::MenuText($menu))
   if($labels.Count -gt 0){
    $labels|Set-Content -Encoding utf8 (Join-Path $Out "tray-$language-labels.txt")
    $combined=$labels -join [Environment]::NewLine
    if($combined -match 'CatCursor|PawCursor' -or $combined -notmatch '1\.0\.0'){throw 'native popup branding/version text mismatch'}
   }else{
    'Native menu did not expose HMENU to this diagnostic; screenshot + production native HMENU unit test remain evidence.'|Set-Content (Join-Path $Out "tray-$language-labels.txt")
   }
   "PASS: real candidate MSG_TRAY→visible native #32768 menu and screenshot, language=$language"|Add-Content (Join-Path $Out 'tray-status.txt')
  }finally{
   if(!$p.HasExited){
    if($control -ne [IntPtr]::Zero){[void][ChasePawTrayQaNative]::PostMessageW($control,0x001f,[UIntPtr]::Zero,[IntPtr]::Zero)}
    if($menu -ne [IntPtr]::Zero){[void][ChasePawTrayQaNative]::PostMessageW($menu,0x0100,[UIntPtr]27,[IntPtr]::Zero)}
    Start-Sleep -Milliseconds 150
    if($control -ne [IntPtr]::Zero){[void][ChasePawTrayQaNative]::PostMessageW($control,0x10,[UIntPtr]::Zero,[IntPtr]::Zero)}
    if(!$p.WaitForExit(5000)){Stop-Process -Id $p.Id -Force}
   }
  }
 }
}finally{$env:LOCALAPPDATA=$oldLocal;$env:APPDATA=$oldApp}
