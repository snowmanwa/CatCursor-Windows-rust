[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$ArtDir,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'disposable hosted Windows only'}
$arch=if([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -eq 'Arm64'){'arm64'}else{'x64'}
$exe=(Resolve-Path -LiteralPath $Exe).Path
$proof=Get-Content -Raw $BuildProof|ConvertFrom-Json
if($proof.source_commit -ne (git rev-parse HEAD).Trim() -or $proof.version -ne '1.2.0' -or $proof.architecture -ne $arch -or $proof.exe.sha256 -ne (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -or $proof.exe.bytes -ne (Get-Item $exe).Length){throw 'exact native candidate proof mismatch'}
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'exclusive QA directory required'};New-Item -ItemType Directory $root|Out-Null
Add-Type -Path (Join-Path $PSScriptRoot 'native-control.cs')
$ids=@(32512,32513,32514,32515,32516,32642,32643,32644,32645,32646,32648,32649,32650,32651,32631,32671,32672)
$mandatory=@(32512,32513,32514,32515,32516,32642,32643,32644,32645,32646,32648,32649,32650,32651)
$records=[Collections.Generic.List[object]]::new();$dialogs=[Collections.Generic.List[string]]::new()
$result=[ordered]@{source=$proof.source_commit;exe_sha256=$proof.exe.sha256;architecture=$arch;physical_windows_tested=$false;status='RUNNING';default_scheme='UNTESTED';custom_scheme='UNTESTED';quiet='UNTESTED';desktop_cursor_animation='UNTESTED';actual_app_owned_messages=$true;emergency_cleanup_used=$false;records=$records;theme_limit_dialogs=$dialogs}
$saved=$env:LOCALAPPDATA;$p=$null;$fixture=[IntPtr]::Zero;$initial=$null;$backup=$null;$key=$null;$customChanged=$false;$confirmedRestore=$false
function Snap {
 $m=[ordered]@{};foreach($id in $ids){$x=[V120NativeControl]::Snapshot($id);$m["$id"]=[ordered]@{available=$x.Available;sha256=$x.Signature;width=$x.Width;height=$x.Height;hotspot=@($x.HotX,$x.HotY);error=$x.Error}}
 return $m
}
function DiffIds($a,$b){$r=@();foreach($id in $ids){if($a["$id"].available -ne $b["$id"].available -or $a["$id"].sha256 -ne $b["$id"].sha256){$r+= $id}};return $r}
function Same($a,$b){return @(DiffIds $a $b).Count -eq 0}
function Dismiss($proc){if($proc -and !$proc.HasExited){foreach($t in [V120NativeControl]::DismissKnownThemeInfo($proc,$exe)){$dialogs.Add($t);Write-Host "QA actual owned theme limitation dialog: $t"}}}
function Children($proc){
 $children=@(Get-CimInstance Win32_Process -Filter ("ParentProcessId="+$proc.Id))
 $ids=@()
 foreach($g in $children){
  if(!$g.ExecutablePath -or ![string]::Equals([IO.Path]::GetFullPath($g.ExecutablePath),$exe,[StringComparison]::OrdinalIgnoreCase) -or $g.CommandLine -notmatch '(?i)(?:^|[\s"])--guard(?:[\s"]|$)'){throw 'unexpected child process'}
  $ids+=[int]$g.ProcessId
 }
 return $ids
}
function GuardId($proc){
 $g=@(Children $proc);if($g.Count -ne 1){throw "actual candidate expected one recovery guard; found $($g.Count)"};return [int]$g[0]
}
function NewProfile([string]$name,[int]$pointer){
 $data=Join-Path $root $name;$prefs=Join-Path $data 'CatCursorPure/preferences.txt';New-Item -Force -ItemType Directory (Split-Path $prefs)|Out-Null
 @('black','78','1','fps=60','sounds=0','opacity=100',("pointer="+$pointer),'pointer_theme_schema=1','baked=0','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0','enhanced_interaction=0')|Set-Content -Encoding ascii $prefs
 return @{data=$data;prefs=$prefs}
}
function PrefMode($profile){$f=Get-Content -Raw $profile.prefs; if($f -match '(?m)^pointer=([0-3])\s*$'){return [int]$Matches[1]};throw 'pointer preference invalid'}
function StartExact($profile){
 if(@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'}).Count -gt 0){throw 'unrelated or prior pet exists'}
 $env:LOCALAPPDATA=$profile.data
 return Start-Process -FilePath $exe -WorkingDirectory $profile.data -PassThru
}
function WaitControl($proc){
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{
  if($proc.HasExited){throw "actual app exited $($proc.ExitCode)"}
  if([V120NativeControl]::Control($proc,$exe) -ne [IntPtr]::Zero){return $true}
  Start-Sleep -Milliseconds 150
 }while($clock.Elapsed.TotalSeconds -lt 18)
 return $false
}
function OwnResources($proc){$proc.Refresh();$gui=[V120NativeControl]::Gui($proc,$exe);return [ordered]@{private_mib=$proc.PrivateMemorySize64/1MB;handles=$proc.HandleCount;threads=$proc.Threads.Count;gdi=$gui[0];user=$gui[1]}}
function Record([string]$label,$base,$snap,$proc){
 $change=@(DiffIds $base $snap);$resources=if($proc -and !$proc.HasExited){OwnResources $proc}else{$null}
 $row=[ordered]@{stage=$label;changed_roles=$change;roles=$snap;resources=$resources;same_as_original=(Same $base $snap)}
 $records.Add($row);Write-Host ("QA_V120_CURSOR_STAGE "+($row|ConvertTo-Json -Depth 12 -Compress));return $row
}
function WaitModeSnapshot($proc,$profile,[int]$next,$base,[string]$stage,[bool]$modified){
 if(![V120NativeControl]::Event($proc,$exe,4,$next)){throw 'owned settings event failed'}
 $clock=[Diagnostics.Stopwatch]::StartNew();$snap=$null
 do{
  if($proc.HasExited){throw 'candidate exited during mode set'}
  Dismiss $proc
  $snap=Snap;$same=Same $base $snap;$pref=PrefMode $profile
  if($pref -eq $next -and (($modified -and !$same) -or (!$modified -and $same))){break}
  Start-Sleep -Milliseconds 150
 }while($clock.Elapsed.TotalSeconds -lt 10)
 $m=PrefMode $profile
 if($m -ne $next){throw "live selected pointer=$next but persisted pointer=$m"}
 if($next -eq 3 -and @(Get-Content $profile.prefs|Where-Object {$_ -eq 'pointer_theme_schema=1'}).Count -ne 1){throw 'selected Theme persisted without the required unique schema marker'}
 $row=Record $stage $base $snap $proc
 if($modified){
   $legacyChanged=@($row.changed_roles|Where-Object{$_ -in $mandatory})
   if($legacyChanged.Count -eq 0 -and $arch -eq 'arm64'){return @{observed=$false;row=$row}}
   if($legacyChanged.Count -ne $mandatory.Count){throw "actual $stage only $($legacyChanged.Count)/$($mandatory.Count) mandatory roles changed"}
 }elseif(!$row.same_as_original){throw "actual $stage did not restore original signatures"}
 return @{observed=$true;row=$row}
}
function ExpectState($proc,$base,[bool]$modified,[string]$label){
 $clock=[Diagnostics.Stopwatch]::StartNew();$snap=$null
 do{
  if($proc.HasExited){throw "candidate exited at $label"}
  Dismiss $proc;$snap=Snap;$same=Same $base $snap
  if($same -ne $modified){break}
  Start-Sleep -Milliseconds 150
 }while($clock.Elapsed.TotalSeconds -lt 8)
 $r=Record $label $base $snap $proc
 if($r.same_as_original -eq $modified){throw "$label did not reach expected original/replaced scheme"}
 if($modified -and @($r.changed_roles|Where-Object{$_ -in $mandatory}).Count -ne 14){throw "$label partial mandatory substitution"}
 return $r
}
function WaitGuardExit([int]$gid){
 try{$g=Get-Process -Id $gid -ErrorAction Stop}catch{return $true}
 if($g.HasExited){return $true}
 try{$path=[V120NativeControl]::Image($g)}catch{if($g.HasExited){return $true};throw}
 if(![string]::Equals([IO.Path]::GetFullPath($path), $exe,[StringComparison]::OrdinalIgnoreCase)){throw 'guard PID changed identity'}
 return $g.WaitForExit(20000)
}
function FinishExit($proc,$base,[string]$label,[bool]$crash){
 $guards=@(Children $proc);if($guards.Count -ne 1){throw "$label guard child missing"}
 $gid=[int]$guards[0]
 if($crash){[V120NativeControl]::Verify($proc,$exe);$proc.Kill();if(!$proc.WaitForExit(10000)){throw 'owned process crash termination failed'}}
 else{if(![V120NativeControl]::Close($proc,$exe)){throw 'owned process graceful close failed'}}
 if(!(WaitGuardExit $gid)){throw 'actual recovery guard did not exit'}
 $clock=[Diagnostics.Stopwatch]::StartNew()
 do{$snap=Snap;if(Same $base $snap){break};Start-Sleep -Milliseconds 150}while($clock.Elapsed.TotalSeconds -lt 8)
 $r=Record $label $base $snap $null
 if(!$r.same_as_original){throw "$label original pointer scheme not restored"}
}
try{
 $initial=Snap;foreach($id in $mandatory){if(!$initial["$id"].available){throw "original mandatory role $id not observable"}}
 $result.original_scheme=$initial
 $profile=NewProfile 'default-profile' 1;$p=StartExact $profile
 if(!(WaitControl $p)){
  if($arch -eq 'arm64'){$result.status='UNTESTED_HOSTED_DESKTOP';$result.reason='owned actual control HWND unavailable; prior v1.1 hosted ARM normal/laser also unobservable';return}
  throw 'owned actual normal control HWND unavailable'
 }
 [void](ExpectState $p $initial $false 'default-system-unmodified')
 $a=WaitModeSnapshot $p $profile 3 $initial 'live-theme-mode3' $true
 if(!$a.observed){$result.status='UNTESTED_HOSTED_CURSOR';$result.reason='ARM stored mode3, but global scheme replacement not observable; not claimed pass';return}
 $guard=GuardId $p;$result.default_guard_pid=$guard
 [void](WaitModeSnapshot $p $profile 1 $initial 'theme-to-system-mode1' $false)
 [void](WaitModeSnapshot $p $profile 0 $initial 'system-to-legacy-laser-mode0' $true)
 [void](WaitModeSnapshot $p $profile 3 $initial 'laser-to-theme-mode3' $true)
 [void](WaitModeSnapshot $p $profile 2 $initial 'theme-to-system-dot-mode2' $false)
 [void](WaitModeSnapshot $p $profile 1 $initial 'system-dot-to-system-mode1' $false)
 $postSwitch=[Collections.Generic.List[object]]::new()
 for($i=1;$i -le 3;$i++){
  [void](WaitModeSnapshot $p $profile 3 $initial "repeat-theme-$i" $true)
  if((GuardId $p) -ne $guard){throw 'mode switch spawned a replacement guard unexpectedly'}
  [void](WaitModeSnapshot $p $profile 1 $initial "repeat-system-$i" $false)
  $postSwitch.Add((OwnResources $p))
 }
 $result.mode_cycle_resources=$postSwitch
 if($postSwitch[-1].gdi -gt $postSwitch[0].gdi+2 -or $postSwitch[-1].user -gt $postSwitch[0].user+2){throw 'sustained GDI/USER resource growth across actual mode cycles'}
 [void](WaitModeSnapshot $p $profile 3 $initial 'theme-before-pause' $true)
 if(![V120NativeControl]::Event($p,$exe,11,0)){throw 'actual pause event failed'}
 [void](ExpectState $p $initial $false 'paused-restores-system')
 if((PrefMode $profile) -ne 3){throw 'pause persisted a different selector'}
 if(![V120NativeControl]::Event($p,$exe,11,0)){throw 'actual resume event failed'}
 [void](ExpectState $p $initial $true 'resume-selected-theme')
 if(![V120NativeControl]::DisplayEvent($p,$exe)){throw 'simulated display-change event failed'}
 [void](ExpectState $p $initial $true 'native-simulated-display-event-keeps-theme')
 if(![V120NativeControl]::Event($p,$exe,14,1)){throw 'enable quiet event failed'}
 $fixture=[V120NativeControl]::MakeQuietFixture($true)
 if([V120NativeControl]::Foreground($fixture)){
  [void](ExpectState $p $initial $false 'real-owned-fullscreen-autoquiet-restores')
  [void][V120NativeControl]::CloseFixture($fixture);$fixture=[V120NativeControl]::MakeQuietFixture($false)
  if([V120NativeControl]::Foreground($fixture)){[void](ExpectState $p $initial $true 'real-owned-small-window-autoquiet-exit');$result.quiet='PASS'}
  else{$result.quiet='UNTESTED_LEAVE_FOREGROUND_HOST_RESTRICTION'}
 }else{$result.quiet='UNTESTED_HOST_FOREGROUND_RESTRICTION'}
 if($fixture -ne [IntPtr]::Zero){[void][V120NativeControl]::CloseFixture($fixture);$fixture=[IntPtr]::Zero}
 if(![V120NativeControl]::Event($p,$exe,14,0)){throw 'disable quiet event failed'}
 [void](ExpectState $p $initial $true 'disable-quiet-theme-recovers')
 FinishExit $p $initial 'graceful-close-active-theme' $false;$p=$null;$confirmedRestore=$true
 $p=StartExact $profile
 if(!(WaitControl $p)){throw 'actual mode3 restart not observable'}
 [void](ExpectState $p $initial $true 'restart-persisted-theme3')
 FinishExit $p $initial 'crash-main-process-production-guard-restores' $true;$p=$null;$confirmedRestore=$true;$result.default_scheme='PASS'
 # Custom scheme test authorized for this disposable account only.
 # Save exact value existence, raw value (no environment expansion), and kind.
 $key=[Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Control Panel\Cursors',$true)
 if($null -eq $key){$result.custom_scheme='UNTESTED_REGISTRY_KEY_MISSING'}
 else{
  $backup=[ordered]@{}
  foreach($name in @('Arrow','IBeam')){
   $exists=$key.GetValueNames() -icontains $name
   $backup[$name]=@{exists=$exists;kind=if($exists){[string]($key.GetValueKind($name))}else{$null};raw=if($exists){$key.GetValue($name,$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)}else{$null}}
  }
  $result.custom_original_registry_kinds=@{Arrow=$backup.Arrow.kind;IBeam=$backup.IBeam.kind}
  $customChanged=$true
  $key.SetValue('Arrow',(Resolve-Path (Join-Path $ArtDir 'role-05-precision-32px.cur')).Path,[Microsoft.Win32.RegistryValueKind]::String)
  $key.SetValue('IBeam',(Resolve-Path (Join-Path $ArtDir 'role-04-forbidden-32px.cur')).Path,[Microsoft.Win32.RegistryValueKind]::String)
  if(![V120NativeControl]::ReloadScheme()){throw 'custom scheme load failed'}
  Start-Sleep -Milliseconds 300
  $custom=Snap;$diff=@(DiffIds $initial $custom)
  [void](Record 'custom-scheme-loaded' $initial $custom $null)
  if((32512 -notin $diff) -or (32513 -notin $diff)){
   $result.custom_scheme='UNTESTED_CUSTOM_SCHEME_NOT_OBSERVABLE'
  }else{
   $cp=NewProfile 'custom-profile' 3;$p=StartExact $cp
   if(!(WaitControl $p)){throw 'actual custom scheme theme startup control unavailable'}
   [void](ExpectState $p $custom $true 'custom-theme-active')
   FinishExit $p $custom 'custom-crash-production-guard-restores-custom' $true;$p=$null
   $result.custom_scheme='PASS'
  }
 }
 $result.status='PASS'
}catch{
 $result.status='FAIL';$result.error=$_.Exception.Message
 throw
}finally{
 if($fixture -ne [IntPtr]::Zero){try{[void][V120NativeControl]::CloseFixture($fixture)}catch{}}
 if($p -and !$p.HasExited){
  try{Dismiss $p;[void][V120NativeControl]::Close($p,$exe)}catch{}
  if(!$p.HasExited){try{[V120NativeControl]::Verify($p,$exe);$p.Kill();[void]$p.WaitForExit(10000)}catch{}}
 }
 # Guaranteed raw, typed registry restoration, then SPI. Test restoration
 # is deliberately separate from the candidate's guard evidence.
 if($customChanged -and $key -and $backup){
  try{
   foreach($name in @('Arrow','IBeam')){
    $b=$backup[$name];if($b.exists){$key.SetValue($name,$b.raw,([Microsoft.Win32.RegistryValueKind][System.Enum]::Parse([Microsoft.Win32.RegistryValueKind],$b.kind)))}
    else{$key.DeleteValue($name,$false)}
   }
   $regRestored=$true
   foreach($name in @('Arrow','IBeam')){
    $b=$backup[$name];$exists=$key.GetValueNames() -icontains $name
    if($exists -ne $b.exists){$regRestored=$false;continue}
    if($exists -and ([string]($key.GetValueKind($name)) -ne $b.kind -or (ConvertTo-Json -Compress -InputObject ($key.GetValue($name,$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames))) -cne (ConvertTo-Json -Compress -InputObject $b.raw))){$regRestored=$false}
   }
   $result.custom_registry_exact_restored=$regRestored
   if(![V120NativeControl]::ReloadScheme()){throw 'restored raw registration but SPI failed'}
   if(!$regRestored){throw 'registry restoration mismatch'}
  }catch{$result.status='FAIL';$result.registry_restore_error=$_.Exception.Message}
 }
 if($key){$key.Dispose()}
 if($initial){
  try{
   $snap=Snap
   if(!(Same $initial $snap)){
    $result.emergency_cleanup_used=$true
    [void][V120NativeControl]::ReloadScheme();Start-Sleep -Milliseconds 300;$snap=Snap
   }
   $result.final_scheme_matches_original=(Same $initial $snap)
   if(!$result.final_scheme_matches_original){$result.status='FAIL';$result.final_restore_error='original pointer signatures not restored'}
  }catch{$result.status='FAIL';$result.final_restore_error=$_.Exception.Message}
 }
 $env:LOCALAPPDATA=$saved
 $result|ConvertTo-Json -Depth 16|Set-Content -Encoding utf8 (Join-Path $root 'lifecycle-summary.json')
 Write-Host ("QA_V120_CURSOR_LIFECYCLE "+($result|ConvertTo-Json -Depth 5 -Compress))
 if($result.status -eq 'FAIL'){throw 'lifecycle or emergency cleanup evidence failed; inspect JSON'}
}
