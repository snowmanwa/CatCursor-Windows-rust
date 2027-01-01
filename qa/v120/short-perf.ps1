[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'X64'){throw 'disposable native x64 Windows runner only'}
$exe=(Resolve-Path $Exe).Path;$proof=Get-Content -Raw $BuildProof|ConvertFrom-Json
if($proof.source_commit -ne (git rev-parse HEAD).Trim() -or $proof.version -ne '1.2.0' -or $proof.architecture -ne 'x64' -or $proof.exe.sha256 -ne (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -or $proof.exe.bytes -ne (Get-Item $exe).Length){throw 'exact built EXE required'}
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'fresh output required'};New-Item -ItemType Directory $root|Out-Null
$old=Join-Path $root 'ChasePaw-v1.1.0-Windows-x64.exe';$oldSha='2d8622230f7236e822c63463a9a4de3d5f54e5aaa488cb9013e160afcc74af37'
curl.exe -fLsS --retry 2 'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64.exe' -o $old
if($LASTEXITCODE -ne 0 -or (Get-FileHash $old -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'old public exact EXE mismatch'}
Add-Type -Path (Join-Path $PSScriptRoot 'native-control.cs')
Add-Type -Path (Join-Path $PSScriptRoot 'motion-probe.cs')
$ids=@(32512,32513,32514,32515,32516,32642,32643,32644,32645,32646,32648,32649,32650,32651,32631,32671,32672)
function Snap{$m=[ordered]@{};foreach($id in $ids){$x=[V120NativeControl]::Snapshot($id);$m["$id"]=$x.Signature};return $m}
function Same($a,$b){foreach($id in $ids){if($a["$id"] -ne $b["$id"]){return $false}};return $true}
function Children($p,$path){
 $r=@(Get-CimInstance Win32_Process -Filter ("ParentProcessId="+$p.Id));$g=@()
 foreach($c in $r){
  if(!$c.ExecutablePath -or ![string]::Equals([IO.Path]::GetFullPath($c.ExecutablePath),$path,[StringComparison]::OrdinalIgnoreCase) -or $c.CommandLine -notmatch '(?i)(?:^|[\s"])--guard(?:[\s"]|$)'){throw 'unexpected child process'}
  $g+=[int]$c.ProcessId
 }
 return $g
}
function Prefs($folder,[int]$mode){
 $data=Join-Path $folder 'appdata';New-Item -Force -ItemType Directory "$data/CatCursorPure"|Out-Null
 @('black','78','1','fps=60','sounds=0','opacity=100',("pointer="+$mode),'pointer_theme_schema=1','baked=0','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0','enhanced_interaction=0')|Set-Content -Encoding ascii "$data/CatCursorPure/preferences.txt"
 $env:LOCALAPPDATA=$data
}
function NoOther{if(@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'}).Count -gt 0){throw 'unrelated or lingering pet process'}}
$baseScheme=Snap;$saved=$env:LOCALAPPDATA;$p=$null
[ordered]@{source=$proof.source_commit;candidate_sha=$proof.exe.sha256;old_release='v1.1.0';old_sha=$oldSha;normal_groups=2;warm_seconds=12;measured_seconds=12;orders=@(@('old','off','theme'),@('theme','off','old'));scope='short same-host actual normal realtime; CPU one-core main and actual guard accounted separately; layer-bounds proxy is NOT physical FPS; no cache bake, no update, no sounds';physical_windows_tested=$false;no_outlier_exclusion=$true}|ConvertTo-Json -Depth 5|Set-Content "$root/plan.json"
Get-CimInstance Win32_Processor|Select Name,NumberOfCores,NumberOfLogicalProcessors|ConvertTo-Json|Set-Content "$root/cpu.json"
Get-CimInstance Win32_OperatingSystem|Select Caption,BuildNumber|ConvertTo-Json|Set-Content "$root/os.json"
$orders=@(@('old','off','theme'),@('theme','off','old'))
try{
 for($i=1;$i -le 2;$i++){
  $order=$orders[$i-1]
  foreach($who in $order){
   NoOther;if(!(Same $baseScheme (Snap))){throw 'system scheme differs before trial'}
   $path=if($who -eq 'old'){$old}else{$exe};$sha=if($who -eq 'old'){$oldSha}else{$proof.exe.sha256}
   $dir=Join-Path $root "normal/pair-$i/$who";New-Item -Force -ItemType Directory $dir|Out-Null
   $mode=if($who -eq 'theme'){3}else{1};Prefs $dir $mode
   $p=Start-Process -FilePath $path -WorkingDirectory $dir -PassThru
   $gid=0;$guard=$null
   $clock=[Diagnostics.Stopwatch]::StartNew()
   do{
    if($p.HasExited){throw 'actual normal app exited during launch'}
    $control=[V120NativeControl]::Control($p,$path)
    $children=@(Children $p $path)
    if($control -ne [IntPtr]::Zero -and (($mode -eq 3 -and $children.Count -eq 1 -and !(Same $baseScheme (Snap))) -or ($mode -eq 1 -and $children.Count -eq 0))){break}
    Start-Sleep -Milliseconds 150
   }while($clock.Elapsed.TotalSeconds -lt 15)
   if($control -eq [IntPtr]::Zero){throw 'normal control HWND missing'}
   if($mode -eq 3){
    if($children.Count -ne 1){throw 'theme recovery guard missing'}
    $gid=[int]$children[0];$guard=Get-Process -Id $gid
    [V120NativeControl]::Verify($guard,$path)
    if(Same $baseScheme (Snap)){throw 'theme did not actually install role objects'}
   }elseif($children.Count -ne 0 -or !(Same $baseScheme (Snap))){throw 'default system cursor unexpectedly modified'}
   Write-Host "V120_NORMAL $i $who (12s warm, 12s measured)"
   $m=[V120MotionProbe]::Measure($p,$path,12,12,(Join-Path $dir 'samples.csv'),$gid)
   if(!$m.CursorRestored -or ![V120NativeControl]::Close($p,$path)){throw 'actual owned normal close failed'}
   if($guard -and !$guard.WaitForExit(20000)){throw 'theme guard did not exit'}
   $clock.Restart();do{$restored=Same $baseScheme (Snap);if($restored){break};Start-Sleep -Milliseconds 150}while($clock.Elapsed.TotalSeconds -lt 8)
   if(!$restored){throw 'normal performance trial did not restore cursor scheme'}
   $m.OwnedProcessClosed=$true;$motion=[ordered]@{};foreach($f in $m.GetType().GetFields()){$motion[$f.Name]=$f.GetValue($m)}
   [ordered]@{variant=$who;pair=$i;order=$order;binary_sha=$sha;motion=$motion;scheme_restored=$restored;requested_mode=$mode}|ConvertTo-Json -Depth 6|Set-Content "$dir/result.json"
   $p=$null
   $env:LOCALAPPDATA=$saved
   Start-Sleep -Milliseconds 300
  }
 }
 # Internal benchmark ignores settings/Theme by design. Actual supported
 # default-path FPS only, not a claimed enabled theme FPS or physical scan.
 for($i=1;$i -le 2;$i++){
  $order=if($i%2){@('old','off')}else{@('off','old')}
  foreach($who in $order){
   NoOther;$path=if($who -eq 'old'){$old}else{$exe};$sha=if($who -eq 'old'){$oldSha}else{$proof.exe.sha256}
   $dir=Join-Path $root "benchmark/pair-$i/$who";New-Item -Force -ItemType Directory $dir|Out-Null;Prefs $dir 1
   $p=Start-Process -FilePath $path -ArgumentList '--benchmark' -WorkingDirectory $dir -PassThru
   if(!$p.WaitForExit(30000) -or $p.ExitCode -ne 0 -or !(Test-Path "$dir/benchmark.txt")){throw 'actual internal benchmark failed'}
   [ordered]@{variant=$who;pair=$i;binary_sha=$sha;order=$order;scope='internal default System benchmark only'}|ConvertTo-Json|Set-Content "$dir/result.json"
   Get-Content "$dir/benchmark.txt";$p=$null;$env:LOCALAPPDATA=$saved
  }
 }
 python (Join-Path $PSScriptRoot 'analyze-short-perf.py') --root $root
 if($LASTEXITCODE -ne 0){throw 'short performance evidence incomplete'}
}finally{
 if($p -and !$p.HasExited){
  try{$ownedPath=[V120NativeControl]::Image($p);if($ownedPath -notin @($exe,$old)){throw 'not owned'};[void][V120NativeControl]::Close($p,$ownedPath)}catch{}
  if(!$p.HasExited){try{$ownedPath=[V120NativeControl]::Image($p);if($ownedPath -in @($exe,$old)){$p.Kill();[void]$p.WaitForExit(10000)}}catch{}}
 }
 $cleanup=$false;if(!(Same $baseScheme (Snap))){$cleanup=$true;[void][V120NativeControl]::ReloadScheme()}
 [ordered]@{emergency_cleanup=$cleanup;original_scheme_recovered=(Same $baseScheme (Snap))}|ConvertTo-Json|Set-Content "$root/cleanup.json"
 $env:LOCALAPPDATA=$saved
 if(!(Same $baseScheme (Snap))){throw 'test cleanup did not recover original scheme'}
}
