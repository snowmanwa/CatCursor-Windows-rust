[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$Out)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'disposable hosted runner only'}
$exe=(Resolve-Path $Exe).Path;$proof=Get-Content -Raw $BuildProof|ConvertFrom-Json
if($proof.source_commit -ne (git rev-parse HEAD).Trim() -or $proof.exe.sha256 -ne (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -or $proof.version -ne '1.1.0'){throw 'actual candidate mismatch'}
if(@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'}).Count -gt 0){throw 'unrelated process present'}
Add-Type -Path (Join-Path $PSScriptRoot 'native-motion-driver.cs') -ErrorAction SilentlyContinue
Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
public static class V110CursorScheme {
 [StructLayout(LayoutKind.Sequential)] struct ICONINFO { [MarshalAs(UnmanagedType.Bool)] public bool icon; public uint hx,hy; public IntPtr mask,color; }
 [StructLayout(LayoutKind.Sequential)] struct BITMAP {public int type,width,height,widthBytes;public ushort planes,bitsPixel;public IntPtr bits;}
 [DllImport("user32")] static extern IntPtr LoadCursorW(IntPtr instance,IntPtr id);
 [DllImport("user32",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] static extern bool GetIconInfo(IntPtr icon,out ICONINFO info);
 [DllImport("gdi32",EntryPoint="GetObjectW")] static extern int GetObject(IntPtr h,int n,out BITMAP b);
 [DllImport("gdi32")] static extern int GetBitmapBits(IntPtr h,int n,[Out]byte[] bits);
 [DllImport("gdi32")] static extern bool DeleteObject(IntPtr h);
 [DllImport("user32")] static extern bool SystemParametersInfoW(uint a,uint b,IntPtr c,uint d);
 static void Need(bool b,string s){if(!b)throw new InvalidOperationException(s);}
 static void Bits(BinaryWriter w,IntPtr h){
   if(h==IntPtr.Zero){w.Write(0);return;}
   BITMAP b;Need(GetObject(h,Marshal.SizeOf(typeof(BITMAP)),out b)>0,"cursor bitmap query");
   int n=checked(b.height*b.widthBytes);Need(n>0&&n<=16*1024*1024,"cursor bitmap dimensions");
   var bytes=new byte[n];Need(GetBitmapBits(h,n,bytes)==n,"cursor bitmap read");
   w.Write(n);w.Write(b.width);w.Write(b.height);w.Write(b.widthBytes);w.Write(b.planes);w.Write(b.bitsPixel);w.Write(bytes);
 }
 public static string Snapshot(int id){
   IntPtr h=LoadCursorW(IntPtr.Zero,new IntPtr(id));Need(h!=IntPtr.Zero,"load system cursor "+id);
   ICONINFO a;Need(GetIconInfo(h,out a),"get cursor bitmap "+id);
   try{
     using(var stream=new MemoryStream()){using(var w=new BinaryWriter(stream)){w.Write(a.hx);w.Write(a.hy);Bits(w,a.mask);Bits(w,a.color);w.Flush();
       using(var sha=SHA256.Create()){return BitConverter.ToString(sha.ComputeHash(stream.ToArray())).Replace("-","").ToLowerInvariant();}
     }}
   } finally {if(a.mask!=IntPtr.Zero)DeleteObject(a.mask);if(a.color!=IntPtr.Zero)DeleteObject(a.color);}
 }
 // Test only emergency cleanup of the disposable runner's system cursor
 // scheme; never count cleanup as the candidate's successful restore.
 public static bool Cleanup(){return SystemParametersInfoW(0x57,0,IntPtr.Zero,0);}
}
'@
$saved=$env:LOCALAPPDATA;$root=Join-Path $env:RUNNER_TEMP ('v110-cursor-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory "$root/CatCursorPure" -Force|Out-Null
$env:LOCALAPPDATA=$root
@('black','78','1','fps=60','sounds=0','opacity=100','pointer=0','baked=0','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0','enhanced_interaction=1')|Set-Content -Encoding ascii "$root/CatCursorPure/preferences.txt"
$ids=@(32512,32513,32514,32515,32516,32642,32643,32644,32645,32646,32648,32649,32650,32651)
function Snapshot { $m=[ordered]@{};foreach($id in $ids){$m["$id"]=[V110CursorScheme]::Snapshot($id)};return $m }
function Same($a,$b){foreach($id in $ids){if($a["$id"] -ne $b["$id"]){return $false}};return $true}
$before=Snapshot;$p=$null;$after=$null;$during=$null;$restored=$false;$changed=$false
try{
 $p=Start-Process -FilePath $exe -WorkingDirectory $root -PassThru
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{
   if($p.HasExited){throw 'normal laser app exited'}
   $during=Snapshot;$changed=!(Same $before $during)
   if($changed){break};Start-Sleep -Milliseconds 200
 }while($clock.Elapsed.TotalSeconds -lt 12)
 if(!$changed){throw 'no actual system cursor replacement; cannot certify restore'}
 if(![ChasePawWarmLong]::CloseOwned($p,$exe)){throw 'owned laser application failed graceful close'}
 $clock.Restart();do{$after=Snapshot;$restored=Same $before $after;if($restored){break};Start-Sleep -Milliseconds 200}while($clock.Elapsed.TotalSeconds -lt 10)
 [ordered]@{source=$proof.source_commit;architecture=$proof.architecture;exe_sha256=$proof.exe.sha256;before=$before;during=$during;after=$after;changed=$changed;restored=$restored;physical_windows_tested=$false;scope='actual private disposable hosted Windows user cursor scheme, all 14 bitmap/hotspot signatures, graceful shutdown'}|ConvertTo-Json -Depth 6|Set-Content $Out
 if(!$restored){throw 'candidate did not recover exact original cursor scheme'}
 Write-Host 'QA_V110_CURSOR_RESTORE 14 actual system cursor bitmap+hotspot signatures restored'
}finally{
 if($p -and !$p.HasExited){try{[void][ChasePawWarmLong]::CloseOwned($p,$exe)}catch{};if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}}
 if(!$restored -and $changed){[void][V110CursorScheme]::Cleanup()}
 $env:LOCALAPPDATA=$saved
}
