[CmdletBinding()]
param([Parameter(Mandatory)][string]$CandidateExe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'Arm64'){throw 'disposable native ARM64 hosted runner only'}
$root=[IO.Path]::GetFullPath($OutDir);New-Item -ItemType Directory $root|Out-Null
$candidate=(Resolve-Path -LiteralPath $CandidateExe).Path;$proof=Get-Content -Raw $BuildProof|ConvertFrom-Json
$candidateSha='c826511bc5e7f526571528eed925ac37bab8247f67cfaa53ecfbaa11648e6422'
if($proof.source_commit -ne (git rev-parse HEAD).Trim() -or $proof.architecture -ne 'arm64' -or $proof.exe.sha256 -ne $candidateSha -or (Get-FileHash $candidate -Algorithm SHA256).Hash.ToLowerInvariant() -ne $candidateSha){throw 'candidate identity'}
$oldPin='42408dea9d7d0183d33cf1861d0f394452a57efa3b555ba8340fe3b39b855fa4'
$old=Join-Path $root 'ChasePaw-v1.0.1-Windows-arm64.exe'
curl.exe -fL --retry 3 https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64.exe -o $old
if($LASTEXITCODE -ne 0 -or (Get-FileHash $old -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldPin){throw 'actual official predecessor hash'}
# Reuse only the prior independent public/owned-window cursor inspection code.
$s=Get-Content -Raw (Join-Path $PSScriptRoot 'cursor-restore.ps1')
$match=[regex]::Match($s,"Add-Type -TypeDefinition @'\r?\n([\s\S]*?)\r?\n'@")
if(!$match.Success){throw 'known QA cursor snapshot helper missing'}
Add-Type -TypeDefinition $match.Groups[1].Value
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class ArmOwnedWindowDiagnosis {
  [StructLayout(LayoutKind.Sequential)] struct RECT{public int l,t,r,b;}
  private delegate bool E(IntPtr h,IntPtr x);
  [DllImport("user32")] static extern bool EnumWindows(E fn,IntPtr x);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w,out uint p);
  [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr w,StringBuilder s,int cap);
  [DllImport("user32",EntryPoint="GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr w,int idx);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32")] static extern bool GetWindowRect(IntPtr w,out RECT r);
  [DllImport("user32")] static extern bool PostMessageW(IntPtr w,uint msg,IntPtr a,IntPtr b);
  public sealed class Seen { public long Handle;public string Class; public bool Visible,Layered;public int Width,Height; }
  public static Seen[] Inspect(uint pid){
    var found=new List<Seen>();
    EnumWindows(delegate(IntPtr h,IntPtr x){uint p;GetWindowThreadProcessId(h,out p);if(p!=pid)return true;
      var b=new StringBuilder(128);GetClassNameW(h,b,b.Capacity);RECT r;GetWindowRect(h,out r);
      found.Add(new Seen{Handle=h.ToInt64(),Class=b.ToString(),Visible=IsWindowVisible(h),Layered=(GetWindowLongPtr(h,-20).ToInt64()&0x80000)!=0,Width=r.r-r.l,Height=r.b-r.t});
      return true;},IntPtr.Zero);
    return found.ToArray();
  }
  public static bool Close(uint pid){
    IntPtr w=IntPtr.Zero;int n=0;foreach(var s in Inspect(pid))if(s.Class=="CatCursorRust.Native.v1"&&!s.Layered){w=new IntPtr(s.Handle);n++;}
    return n==1&&PostMessageW(w,0x10,IntPtr.Zero,IntPtr.Zero);
  }
}
'@
$ids=@(32512,32513,32514,32515,32516,32642,32643,32644,32645,32646,32648,32649,32650,32651)
function Snapshot { $m=[ordered]@{};foreach($id in $ids){$m["$id"]=[V110CursorScheme]::Snapshot($id)};return $m }
function Same($a,$b){foreach($id in $ids){if($a["$id"] -ne $b["$id"]){return $false}};return $true}
$all=@()
$savedLocal=$env:LOCALAPPDATA
# Same fresh runner, same prefs except feature toggle and app version.
foreach($mode in @('system','laser')){
 foreach($who in @('baseline','candidate')){
  $exe=if($who -eq 'baseline'){$old}else{$candidate}
  $pin=if($who -eq 'baseline'){$oldPin}else{$candidateSha}
  $other=@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'})
  if($other.Count -ne 0){throw 'unrelated or lingering process before next owned comparison'}
  $dir=Join-Path $root "$mode-$who";New-Item -ItemType Directory "$dir/CatCursorPure" -Force|Out-Null
  $laser=$mode -eq 'laser';$pref=if($laser){0}else{1}
  @('black','78',([int]$laser).ToString(),'fps=60','sounds=0','opacity=100',"pointer=$pref",'baked=0','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0',('enhanced_interaction='+[int]($who -eq 'candidate')))|Set-Content -Encoding ascii "$dir/CatCursorPure/preferences.txt"
  $env:LOCALAPPDATA=$dir
  $before=Snapshot;$during=$before;$after=$before;$p=$null;$changed=$false;$visible=$false;$control=$false;$graceful=$false;$restored=$false;$out=@();$naturalExit=$null
  try{
   $p=Start-Process -FilePath $exe -WorkingDirectory $dir -PassThru
   $timer=[Diagnostics.Stopwatch]::StartNew()
   do{
    if($p.HasExited){$naturalExit=$p.ExitCode;break}
    $windows=@([ArmOwnedWindowDiagnosis]::Inspect([uint32]$p.Id))
    $control=$control -or @($windows|Where-Object {$_.Class -eq 'CatCursorRust.Native.v1' -and !$_.Layered}).Count -eq 1
    $visible=$visible -or @($windows|Where-Object {$_.Class -eq 'CatCursorRust.Native.v1' -and $_.Layered -and $_.Visible -and $_.Width -gt 0 -and $_.Height -gt 0}).Count -gt 0
    if($laser -and !$changed){$during=Snapshot;$changed=!(Same $before $during)}
    $out+= [ordered]@{t=$timer.Elapsed.TotalSeconds;windows=$windows;control=$control;visible_layer=$visible;cursor_changed=$changed}
    if($visible -and $control -and (!$laser -or $changed)){break}
    Start-Sleep -Milliseconds 300
   }while($timer.Elapsed.TotalSeconds -lt 20)
   if(!$p.HasExited){
    $graceful=[ArmOwnedWindowDiagnosis]::Close([uint32]$p.Id) -and $p.WaitForExit(15000)
    if(!$graceful -and !$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}
   }
   if($laser -and $changed){
    $timer.Restart();do{$after=Snapshot;$restored=Same $before $after;if($restored){break};Start-Sleep -Milliseconds 200}while($timer.Elapsed.TotalSeconds -lt 10)
   }
   $row=[ordered]@{version=$who;mode=$mode;sha256=$pin;control=$control;visible_layer=$visible;actual_cursor_replaced=$changed;graceful_close=$graceful;actual_cursor_restored=$restored;natural_exit=$naturalExit;observations=$out;before=$before;during=$during;after=$after;physical_windows_tested=$false}
   $all+= $row;$row|ConvertTo-Json -Depth 8|Set-Content (Join-Path $dir 'result.json')
   $row|Select version,mode,control,visible_layer,actual_cursor_replaced,graceful_close,actual_cursor_restored,natural_exit|ConvertTo-Json|Write-Host
  }finally{
   if($p -and !$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}
   if($laser -and $changed -and !$restored){[void][V110CursorScheme]::Cleanup()}
   $env:LOCALAPPDATA=$savedLocal
  }
  Start-Sleep -Seconds 2
 }
}
$normalOld=$all|Where-Object {$_.version -eq 'baseline' -and $_.mode -eq 'system'}
$normalNew=$all|Where-Object {$_.version -eq 'candidate' -and $_.mode -eq 'system'}
$laserOld=$all|Where-Object {$_.version -eq 'baseline' -and $_.mode -eq 'laser'}
$laserNew=$all|Where-Object {$_.version -eq 'candidate' -and $_.mode -eq 'laser'}
$regression=($normalOld.visible_layer -and !$normalNew.visible_layer) -or ($laserOld.actual_cursor_replaced -and !$laserNew.actual_cursor_replaced) -or ($laserNew.actual_cursor_replaced -and !$laserNew.actual_cursor_restored)
$normal=if($normalOld.visible_layer -and $normalNew.visible_layer){'BOTH_VISIBLE'}elseif(!$normalOld.visible_layer -and !$normalNew.visible_layer){'BOTH_UNAVAILABLE_HOSTED_NORMAL_UNVERIFIED'}elseif($normalNew.visible_layer){'CANDIDATE_VISIBLE_PRIOR_UNAVAILABLE'}else{'REGRESSION'}
$laser=if($laserOld.actual_cursor_replaced -and $laserNew.actual_cursor_replaced -and $laserNew.actual_cursor_restored){'RESTORED_HOSTED'}elseif(!$laserOld.actual_cursor_replaced -and !$laserNew.actual_cursor_replaced){'BOTH_UNAVAILABLE_HOSTED_CURSOR_UNVERIFIED'}elseif($laserNew.actual_cursor_replaced -and $laserNew.actual_cursor_restored){'CANDIDATE_REPLACED_RESTORED_PRIOR_UNAVAILABLE'}else{'REGRESSION'}
[ordered]@{source=$proof.source_commit;original_runtime_failure='53143442941 / 164566173725';normal=$normal;laser=$laser;regression_observed=$regression;physical_windows_tested=$false;all=$all}|ConvertTo-Json -Depth 9|Set-Content (Join-Path $root 'diagnosis-summary.json')
Write-Host "ARM_DIAGNOSIS_RESULT normal=$normal laser=$laser regression=$regression"
if($regression){throw 'same-machine old normal/laser vs candidate observed regression'}
