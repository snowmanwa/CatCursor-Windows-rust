# Common native app and cursor helpers for the isolated hosted full 17-role safe suite.
# Do not execute on the owner's computer. Actual pointer-role snapshots,
# registry bytes, and app owner messages; no fake mode selector or hidden
# global input injection. Scripts using this file must restore fixture state.
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'disposable GitHub-hosted account only'}
if(-not ('V120ThemeControl' -as [type])){Add-Type -Path (Join-Path $PSScriptRoot 'native-control.cs')}
if(-not ('V120ThemeRegistry' -as [type])){Add-Type -Path (Join-Path $PSScriptRoot 'raw-registry.cs')}
$script:RoleIds=@(32512,32649,32514,32650,32648,32515,32513,32651,32631,32516,32645,32644,32642,32643,32646,32671,32672)

function Confirm-Arch{
 $s=[Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
 if($s -eq 'X64'){return 'x64'}elseif($s -eq 'Arm64'){return 'arm64'}else{throw "unexpected native Windows architecture $s"}
}
function Assert-ExactBuild([string]$Exe,[string]$BuildProof){
 $p=Get-Content -Raw $BuildProof|ConvertFrom-Json
 $a=Confirm-Arch
 if($p.source_commit -ne (git rev-parse HEAD).Trim() -or $p.architecture -ne $a -or $p.version -ne '1.3.0' -or $p.exe.sha256 -ne (Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash.ToLowerInvariant() -or $p.exe.bytes -ne (Get-Item -LiteralPath $Exe).Length){throw 'candidate EXE not exact frozen native source/proof'}
 return $p
}
function Snap-Roles{
 $m=[ordered]@{}
 foreach($id in $script:RoleIds){
  $x=[V120ThemeControl]::Snapshot($id)
  $m["$id"]=[ordered]@{available=$x.Available;sha256=$x.Signature;width=$x.Width;height=$x.Height;hotspot=@($x.HotX,$x.HotY);mask_color_sha256=$x.BitmapSignature;explicit_native_frame_hashes=$x.ExplicitFrameHashes;distinct_native_frames=$x.DistinctFrames;error=$x.Error}
 }
 return $m
}
function Diff-Roles($a,$b){
 $d=@()
 foreach($id in $script:RoleIds){
  if($a["$id"].available -ne $b["$id"].available -or $a["$id"].sha256 -ne $b["$id"].sha256 -or $a["$id"].width -ne $b["$id"].width -or $a["$id"].height -ne $b["$id"].height -or (($a["$id"].hotspot -join ',') -ne ($b["$id"].hotspot -join ','))){$d+=$id}
 }
 return $d
}
function Check-AllRolesObservable($snap){foreach($id in $script:RoleIds){if(!$snap["$id"].available){throw "native system role $id unavailable: $($snap["$id"].error)"}}}
function Scheme-Same($baseline,$actual){return @(Diff-Roles $baseline $actual).Count -eq 0}
function Scheme-AllTheme($baseline,$actual){
 $d=@(Diff-Roles $baseline $actual)
 return $d.Count -eq 17 -and $actual["32514"].distinct_native_frames -eq 8 -and $actual["32650"].distinct_native_frames -eq 8
}
function Registry-Snapshot {
 $raw=[V120ThemeRegistry]::Snapshot()
 return [ordered]@{sha256=[V120ThemeRegistry]::Signature($raw);raw=$raw}
}
function Assert-Registry($baseline){
 $cur=Registry-Snapshot
 if($baseline.sha256 -ne $cur.sha256){throw "current registry scheme/pointed file bytes changed: $($baseline.sha256) -> $($cur.sha256)"}
 return $cur
}
function Write-Evidence($obj,[string]$path){
 $obj|ConvertTo-Json -Depth 30|Set-Content -Encoding utf8 -LiteralPath $path
}
function New-Profile([string]$root,[string]$name,[int]$mode=1,[bool]$baked=$false){
 if($mode -notin @(0,1,2)){throw 'only original PointerMode 0/1/2'}
 $data=Join-Path $root $name
 $prefs=Join-Path $data 'CatCursorPure/preferences.txt'
 if(Test-Path $data){throw 'fresh profile required'}
 New-Item -ItemType Directory (Split-Path $prefs) -Force|Out-Null
 @('black','78','1','fps=60','sounds=0','opacity=100',("pointer="+$mode),'chasepaw_cursor_theme=0',("baked="+[int]$baked),'updates=0','updates_schema=1','language=en','rate=60','autoquiet=0','enhanced_interaction=0')|Set-Content -Encoding ascii -LiteralPath $prefs
 return [ordered]@{data=$data;prefs=$prefs}
}
function Read-Prefs($profile){
 $raw=Get-Content -Raw -LiteralPath $profile.prefs
 $point=@([regex]::Matches($raw,'(?m)^pointer=([0-2])\s*$'))
 $theme=@([regex]::Matches($raw,'(?m)^chasepaw_cursor_theme=([01])\s*$'))
 if($point.Count -ne 1 -or $theme.Count -ne 1){throw 'missing/duplicate stable cursor preference fields'}
 return [ordered]@{pointer=[int]$point[0].Groups[1].Value;enabled=$theme[0].Groups[1].Value -eq '1';sha256=(Get-FileHash -LiteralPath $profile.prefs -Algorithm SHA256).Hash.ToLowerInvariant()}
}
function No-OtherPets {
 if(@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'}).Count -gt 0){throw 'unrelated or lingering pet process; do not interfere'}
}
function Start-Owned([string]$exe,$profile){
 No-OtherPets
 $env:LOCALAPPDATA=$profile.data
 return Start-Process -FilePath $exe -WorkingDirectory $profile.data -PassThru
}
function Wait-Control($p,[string]$exe){
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{
  if($p.HasExited){throw "actual App exited before owner HWND: $($p.ExitCode)"}
  if([V120ThemeControl]::Control($p,$exe) -ne [IntPtr]::Zero){return $true}
  Start-Sleep -Milliseconds 125
 }while($clk.Elapsed.TotalSeconds -lt 18)
 return $false
}
function Children-Guard($p,[string]$exe){
 $rows=@(Get-CimInstance Win32_Process -Filter ("ParentProcessId="+$p.Id))
 $ids=@()
 foreach($r in $rows){
  if(!$r.ExecutablePath -or ![string]::Equals([IO.Path]::GetFullPath($r.ExecutablePath),$exe,[StringComparison]::OrdinalIgnoreCase) -or $r.CommandLine -notmatch '(?i)(?:^|[\s"])--guard(?:[\s"]|$)'){throw 'unexpected candidate child identity'}
  $ids+=[int]$r.ProcessId
 }
 if($ids.Count -gt 1){throw 'multiple actual cursor guards'}
 return $ids
}
function Wait-GuardExit([int]$gid,[string]$exe){
 try{$g=Get-Process -Id $gid -ErrorAction Stop}catch{return $true}
 if($g.HasExited){return $true}
 try{$path=[V120ThemeControl]::Image($g)}catch{if($g.HasExited){return $true};throw}
 if(![string]::Equals([IO.Path]::GetFullPath($path),$exe,[StringComparison]::OrdinalIgnoreCase)){throw 'guard PID identity changed'}
 return $g.WaitForExit(20000)
}
function Own-Resources($p,[string]$exe){
 $p.Refresh();$gui=[V120ThemeControl]::Gui($p,$exe)
 $children=@(Children-Guard $p $exe)
 $guardMiB=0;$guardGdi=0;$guardUser=0;$guardHandles=0;$guardThreads=0
 if($children.Count -eq 1){$g=Get-Process -Id $children[0];[V120ThemeControl]::Verify($g,$exe);$g.Refresh();$gg=[V120ThemeControl]::Gui($g,$exe);$guardMiB=$g.PrivateMemorySize64/1MB;$guardGdi=$gg[0];$guardUser=$gg[1];$guardHandles=$g.HandleCount;$guardThreads=$g.Threads.Count}
 return [ordered]@{main_private_mib=$p.PrivateMemorySize64/1MB;guard_private_mib=$guardMiB;private_mib=$p.PrivateMemorySize64/1MB+$guardMiB;main_gdi=$gui[0];guard_gdi=$guardGdi;main_user=$gui[1];guard_user=$guardUser;main_handles=$p.HandleCount;guard_handles=$guardHandles;main_threads=$p.Threads.Count;guard_threads=$guardThreads}
}
function Invoke-MenuSettings($p,[string]$exe,[bool]$old=$false){
 # Windows UI Automation, scoped to the verified real candidate PID and
 # exact visible Settings menu label. No global input, no foreground bypass.
 [V120ThemeControl]::Verify($p,$exe)
 # Start/compile accessibility helper before opening the real popup; it
 # shares this console and waits for our actual tray-WndProc event signal.
 $scratch=Join-Path ([IO.Path]::GetTempPath()) ('chasepaw-owned-menu-'+[guid]::NewGuid().ToString('N'))
 New-Item -ItemType Directory $scratch|Out-Null
 $ready=Join-Path $scratch 'ready';$go=Join-Path $scratch 'go';$stdout=Join-Path $scratch 'out.txt';$stderr=Join-Path $scratch 'err.txt'
 $tool=Join-Path $PSScriptRoot 'invoke-settings-menu.ps1'
 $argLine="-NoLogo -NoProfile -NonInteractive -File `"$tool`" -OwnerPid $($p.Id) -ExpectedExe `"$exe`" -ReadyFile `"$ready`" -GoFile `"$go`""
 $helper=Start-Process -FilePath (Get-Command powershell.exe).Source -ArgumentList $argLine -NoNewWindow -RedirectStandardOutput $stdout -RedirectStandardError $stderr -PassThru
 $menuExit=$null
 try{
  $clk=[Diagnostics.Stopwatch]::StartNew()
  do{if($helper.HasExited){throw 'accessibility companion exited before real popup signal'};if(Test-Path -LiteralPath $ready){break};Start-Sleep -Milliseconds 80}while($clk.Elapsed.TotalSeconds -lt 30)
  if(!(Test-Path -LiteralPath $ready)){throw 'accessibility companion compile/ready timed out'}
  if(![V120ThemeControl]::OpenTrayMenu($p,$exe)){throw 'real tray menu event unavailable'}
  [IO.File]::WriteAllText($go,'actual tray event posted')
  if(!$helper.WaitForExit(20000)){throw 'actual menu accessibility action timed out'}
  $menuExit=$helper.ExitCode
 }finally{
  if(!$helper.HasExited){$helper.Kill();[void]$helper.WaitForExit(5000)}
  foreach($f in @($stdout,$stderr)){if(Test-Path -LiteralPath $f){Get-Content -LiteralPath $f|ForEach-Object{Write-Host $_}}}
  if($menuExit -ne 0){[void][V120ThemeControl]::CancelOwnedTrayMenu($p,$exe)}
  # Only the four files in this exclusive QA helper directory.
  foreach($f in @($ready,$go,$stdout,$stderr)){if(Test-Path -LiteralPath $f){Remove-Item -LiteralPath $f}}
  Remove-Item -LiteralPath $scratch
 }
 if($menuExit -ne 0){
  if($menuExit -eq 42){throw 'UNTESTED_HOSTED_MENU: actual owned foreground Settings popup inaccessible'}
  throw 'actual owned Settings tray menu invocation failed'
 }
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{
  if($p.HasExited){throw 'actual application closed while opening settings'}
  $mid=if($old){2167}else{2190};$lid=if($old){1005}else{1024}
  $modern=@([V120ThemeControl]::ControlEvidence($p,$exe,$mid))
  $legacy=@([V120ThemeControl]::ControlEvidence($p,$exe,$lid))
  if($modern.Count -eq 1 -and $legacy.Count -eq 0){return 'modern'}
  if($legacy.Count -eq 1 -and $modern.Count -eq 0){return 'legacy'}
  Start-Sleep -Milliseconds 125
 }while($clk.Elapsed.TotalSeconds -lt 10)
 throw 'actual settings theme control was not observed'
}
function Click-ThemeControl($p,[string]$exe,[string]$ui,[bool]$recover=$false){
 $id=if($ui -eq 'modern'){if($recover){2168}else{2167}}elseif($ui -eq 'legacy'){if($recover){1025}else{1024}}else{throw 'unknown real Settings UI'}
 if(![V120ThemeControl]::ClickControl($p,$exe,$id)){throw "actual owned cursor control $id not clickable"}
}
function Click-PointerMode($p,[string]$exe,[string]$ui,[int]$mode){
 if($mode -notin @(0,1,2)){throw 'old pointer mode only'}
 if($ui -eq 'modern'){
   if(![V120ThemeControl]::ClickControl($p,$exe,2120+$mode)){throw 'actual modern old pointer control unavailable'}
 }else{
   if(![V120ThemeControl]::SelectLegacyCombo($p,$exe,1005,$mode)){throw 'actual old pointer combo unavailable'}
 }
}
function Wait-Modal($p,[string]$exe,$contract,[string]$kind){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{
  if($p.HasExited){throw "App exited while waiting for $kind modal"}
  $m=@([V120ThemeControl]::Modals($p,$exe))
  if($m.Count -ne 0){
   if($m.Count -ne 1){throw 'unexpected additional modal'}
   $x=$m[0]
   $rule=$contract.dialogs.$kind
   if($null -eq $rule -or $x.Title -cne $rule.title -or !($x.Body -match $rule.body_regex)){throw "unexpected real App dialog $($x.Title): $($x.Body)"}
   return $x
  }
  Start-Sleep -Milliseconds 125
 }while($clock.Elapsed.TotalSeconds -lt 10)
 throw "expected real App $kind modal did not appear"
}
function Wait-State($p,[string]$exe,$profile,$base,$registry,[string]$stage,[string]$state,[Nullable[bool]]$theme=$null,[Nullable[int]]$mode=$null){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 $snap=$null;$pref=$null;$matched=$false
 do{
  if($p.HasExited){throw "candidate exited in stage $stage"}
  $unexpected=@([V120ThemeControl]::Modals($p,$exe))
  if($unexpected.Count){throw "unexpected owned modal during ${stage}: $($unexpected[0].Title): $($unexpected[0].Body)"}
  $snap=Snap-Roles;$pref=Read-Prefs $profile
  $scheme=if($state -eq 'theme'){Scheme-AllTheme $base $snap}elseif($state -eq 'original'){Scheme-Same $base $snap}else{throw 'unknown expected state'}
  $matched=$scheme -and ($null -eq $theme -or $theme -eq $pref.enabled) -and ($null -eq $mode -or $mode -eq $pref.pointer)
  if($matched){break}
  Start-Sleep -Milliseconds 125
 }while($clock.Elapsed.TotalSeconds -lt 10)
 $r=Assert-Registry $registry
 $diff=@(Diff-Roles $base $snap)
 $row=[ordered]@{stage=$stage;matched=$matched;expected=$state;changed_roles=$diff;roles=$snap;registry_sha256=$r.sha256;prefs=$pref;resources=(Own-Resources $p $exe)}
 if(!$matched){
  # A separately documented hosted ARM display restriction can remain
  # explicitly unobserved, never silently converted into a successful case.
  if((Confirm-Arch) -eq 'arm64' -and $state -eq 'theme' -and $diff.Count -eq 0 -and $pref.enabled){$row.unobserved_hosted_arm=$true;return $row}
  Write-Host ("BATCH1_FAILED_STATE "+($row|ConvertTo-Json -Depth 20 -Compress));throw "real App $stage state mismatch: changed IDs $($diff -join ',') prefs $($pref|ConvertTo-Json -Compress)"
 }
 return $row
}
function Finish-Exit($p,[string]$exe,$base,$registry,[bool]$crash){
 $g=@(Children-Guard $p $exe)
 if($crash){
  [V120ThemeControl]::Verify($p,$exe);$p.Kill();if(!$p.WaitForExit(10000)){throw 'actual main process termination failed'}
 }else{
  if(![V120ThemeControl]::Close($p,$exe)){throw 'actual candidate graceful close failed'}
 }
 foreach($gid in $g){if(!(Wait-GuardExit $gid $exe)){throw 'actual candidate guard did not exit'}}
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{$snap=Snap-Roles;if(Scheme-Same $base $snap){break};Start-Sleep -Milliseconds 125}while($clock.Elapsed.TotalSeconds -lt 8)
 if(!(Scheme-Same $base $snap)){throw 'actual exit/guard failed original scheme restoration'}
 $r=Assert-Registry $registry
 return [ordered]@{actual_main_crash=$crash;guard_pids=$g;actual_role_signatures_restored=$true;registry_sha256=$r.sha256;roles=$snap}
}

function Get-OldReleaseFile([string]$dir,[string]$kind,[string]$arch){
 if($kind -notin @('exe','setup') -or $arch -notin @('x64','arm64')){throw 'unsupported fixed comparator'}
 $names=@{'x64-exe'=@('ChasePaw-v1.2.0-Windows-x64.exe','5d069520d5706a189d349ce7ea3905307a17c218748b5135b9bbe1d475fd6250');'arm64-exe'=@('ChasePaw-v1.2.0-Windows-arm64.exe','993c3fb68eda6b7eb9d300866ff7374877bb46b19cc70c2f2e0dd5ea397a52f7');'x64-setup'=@('ChasePaw-v1.2.0-Windows-x64-Setup.exe','49715d0dcf0085e44abd54eb96f407fccb7a81174d287e3c6d399bd25009214a');'arm64-setup'=@('ChasePaw-v1.2.0-Windows-arm64-Setup.exe','240d08077608e9ea0b9caad1ac9f0d60140912995edea1edfd33b066e06bf9ec')}
 $want=$names["$arch-$kind"];New-Item -ItemType Directory -Force $dir|Out-Null
 $file=Join-Path $dir $want[0]
 if(!(Test-Path -LiteralPath $file)){
  curl.exe -fLsS --retry 2 "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/$($want[0])" -o $file
  if($LASTEXITCODE -ne 0){throw 'actual previous public release file download failed'}
 }
 $file=(Resolve-Path -LiteralPath $file).Path
 if((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -ne $want[1]){throw 'v1.2.0 exact published SHA mismatch'}
 return [ordered]@{file=$file;sha256=$want[1];release='v1.2.0';source='03a6c1a18567dbccf0d5d7912cbab8e0213891b4';published_proof_run=53165149236}
}
