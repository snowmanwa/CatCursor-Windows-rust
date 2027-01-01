[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$ArtDir,[Parameter(Mandatory)][Alias('Contract')][string]$ContractPath,[Parameter(Mandatory)][string]$OutDir)
. (Join-Path $PSScriptRoot 'common.ps1')
. (Join-Path $PSScriptRoot 'recovery-proof.ps1')
$exe=(Resolve-Path -LiteralPath $Exe).Path;$proof=Assert-ExactBuild $exe $BuildProof;$arch=Confirm-Arch
$contract=Get-Content -Raw -LiteralPath $ContractPath|ConvertFrom-Json
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'exclusive output directory'}
New-Item -ItemType Directory $root|Out-Null
$records=[Collections.Generic.List[object]]::new()
$result=[ordered]@{source=$proof.source_commit;exe_sha256=$proof.exe.sha256;architecture=$arch;status='RUNNING';physical_windows_tested=$false;actual_settings_controls=$false;default_scheme='UNTESTED';custom_scheme='UNTESTED';candidate_guard_crash='UNTESTED';double_crash_restart='UNTESTED';conflict_choices='UNTESTED';permissions_failure='UNTESTED';quiet='UNTESTED';explicit_anim_frames='see independent native artifact';actual_wall_clock_animation='UNTESTED';emergency_cleanup_used=$false;records=$records}
$saved=$env:LOCALAPPDATA;$p=$null;$fixture=[IntPtr]::Zero;$initial=$null;$originalReg=$null;$customSaved=@();$customChanged=$false;$base=$null;$reg=$null;$profile=$null
function Add-Row($row){$records.Add($row);Write-Host ("V120_SAFE_STAGE "+($row|ConvertTo-Json -Depth 20 -Compress))}
function Record-State([string]$stage,[string]$state,[Nullable[bool]]$theme=$null,[Nullable[int]]$mode=$null){
 $r=Wait-State $p $exe $profile $base $reg $stage $state $theme $mode
 Add-Row $r
 if($r.Contains('unobserved_hosted_arm') -and $r.unobserved_hosted_arm){$result.status='UNTESTED_HOSTED_ARM_CURSOR';throw 'ARM global role substitutions not observed'}
 return $r
}
function Assert-NoPending([string]$label){if(Test-Pending $profile $contract){throw "$label left pending recovery backup unexpectedly"}}
function User-Enable([bool]$approve){
 Assert-NoPending 'before explicit enable';$pref=Read-Prefs $profile
 if($pref.enabled){throw 'explicit enable fixture expected theme OFF'}
 if(!(Scheme-Same $base (Snap-Roles))){throw 'theme enable must start from original system scheme'}
 Click-ThemeControl $p $exe $script:ui
 $m=Wait-Modal $p $exe $contract 'confirm'
 if(!$m.HasOk -or !$m.HasCancel -or $m.DefaultButton -ne 2){throw 'real confirmation does not default to Cancel'}
 # No mutation, no persisted opt-in while the real dialog is open.
 if(!(Scheme-Same $base (Snap-Roles)) -or (Read-Prefs $profile).sha256 -ne $pref.sha256){throw 'pre-confirmation global or preference mutation'}
 [void](Assert-Registry $reg);Assert-NoPending 'before confirmation'
 Add-Row ([ordered]@{stage='real-enable-confirmation';dialog_title=$m.Title;dialog_body=$m.Body;default_button=$m.DefaultButton;answer=if($approve){'OK'}else{'Cancel'};pre_confirm_unchanged=$true})
 [V120ThemeControl]::Answer($p,$exe,$m,($(if($approve){1}else{2})))
 if(!$approve){
  Start-Sleep -Milliseconds 250
  [void](Record-State 'cancel-no-cursor-or-preference-change' 'original' $false 1)
  if((Read-Prefs $profile).sha256 -ne $pref.sha256){throw 'cancel rewrote preferences'}
  Assert-NoPending 'cancel'
 }else{
  $r=Record-State 'confirmed-real-17-role-theme' 'theme' $true 1
  $children=@(Children-Guard $p $exe);if($children.Count -ne 1){throw 'active theme has no real production guard'}
  $b=Verify-PendingBackup $profile $contract $reg $root ("backup-"+$records.Count)
  Add-Row ([ordered]@{stage='actual-durable-backup-observed-active-theme';actual_role_count=$r.changed_roles.Count;guard_pid=$children[0];backup=$b})
 }
}
function User-Recover{
 Click-ThemeControl $p $exe $script:ui $true
 [void](Record-State 'one-click-recover-real-system-scheme' 'original' $false 1)
 Assert-NoPending 'one-click restore'
}
function Open-AppSettings {
 if(!(Wait-Control $p $exe)){
  if($arch -eq 'arm64'){$result.status='UNTESTED_HOSTED_ARM_DESKTOP';throw 'owned HWND not observable on hosted ARM'}
  throw 'actual App control HWND not observed'
 }
 try{
  $script:ui=Invoke-MenuSettings $p $exe
 }catch{
  if($_.Exception.Message -like 'UNTESTED_HOSTED_MENU*'){$result.status="UNTESTED_HOSTED_"+$arch.ToUpperInvariant()+"_MENU"}
  elseif($arch -eq 'arm64'){$result.status='UNTESTED_HOSTED_ARM_UI'}
  throw
 }
 $result.actual_settings_controls=$true
 Add-Row ([ordered]@{stage='real-tray-settings';kind=$script:ui;application_pid=$p.Id})
}
function Old-LaserBaseline{
 $old=Get-OldReleaseFile (Join-Path $root 'old-release') 'exe' $arch
 $script:profile=New-Profile $root 'frozen-v110-laser-baseline' 0
 $script:p=Start-Owned $old.file $profile
 if(!(Wait-Control $p $old.file)){
   if($arch -eq 'arm64'){$result.status='UNTESTED_HOSTED_ARM_DESKTOP';throw 'actual published old normal/laser owner HWND unobservable on ARM'}
   throw 'actual published old Laser baseline missing'
 }
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{$snap=Snap-Roles;$diff=@(Diff-Roles $initial $snap);if($diff.Count -eq 14){break};Start-Sleep -Milliseconds 125}while($clk.Elapsed.TotalSeconds -lt 10)
 if($diff.Count -ne 14){
  if($arch -eq 'arm64' -and $diff.Count -eq 0){$result.status='UNTESTED_HOSTED_ARM_CURSOR';throw 'actual published v1.1.0 legacy Laser also unobserved'}
  throw "actual published v1.1.0 legacy Laser role substitution $($diff.Count)/14"
 }
 $script:oldLaser=$snap;Add-Row ([ordered]@{stage='exact-published-v1.1.0-Laser-role-baseline';binary_sha256=$old.sha256;changed_roles=$diff;roles=$snap})
 Add-Row (Finish-Exit $p $old.file $initial $originalReg $false);$script:p=$null
}
function Default-RolesFixture{
 $script:base=$initial;$script:reg=$originalReg
 $script:profile=New-Profile $root 'default-profile'
 $script:p=Start-Owned $exe $profile;Open-AppSettings
 [void](Record-State 'default-OFF-retains-original' 'original' $false 1)
 Click-PointerMode $p $exe $script:ui 0
 Add-Row (Wait-State $p $exe $profile $oldLaser $reg 'candidate-theme-OFF-legacy-Laser-exact-v1.1' 'original' $false 0)
 Click-PointerMode $p $exe $script:ui 1
 [void](Record-State 'legacy-Laser-to-System-restores' 'original' $false 1)
 User-Enable $false
 User-Enable $true
 $script:themeOriginal=Snap-Roles
 # Existing pointer mode semantics and separate opt-in. DOT suspends theme
 # without clearing the stored preference; returning System reapplies.
 Click-PointerMode $p $exe $script:ui 2
 [void](Record-State 'SystemDot-suspends-theme-retains-opt-in' 'original' $true 2)
 Click-PointerMode $p $exe $script:ui 1
 [void](Record-State 'System-reactivates-stored-theme' 'theme' $true 1)
 if(!(Scheme-Same $themeOriginal (Snap-Roles))){throw 'same-key theme changed on system resume'}
 Click-PointerMode $p $exe $script:ui 0
 Add-Row (Wait-State $p $exe $profile $oldLaser $reg 'theme-suspended-by-legacy-Laser-exact-v1.1' 'original' $true 0)
 Click-PointerMode $p $exe $script:ui 1
 [void](Record-State 'System-reactivates-theme-after-Laser' 'theme' $true 1)
 # Quiet and pause are the existing real App events; they do not re-ask
 # consent. The actual user preference remains enabled and resumes in System.
 if(![V120ThemeControl]::Event($p,$exe,11,0)){throw 'actual pause event failed'}
 [void](Record-State 'manual-pause-system-restore' 'original' $true 1)
 if(![V120ThemeControl]::Event($p,$exe,11,0)){throw 'actual resume event failed'}
 [void](Record-State 'manual-resume-theme' 'theme' $true 1)
 if(![V120ThemeControl]::Event($p,$exe,14,1)){throw 'quiet-enable event failed'}
 $script:fixture=[V120ThemeControl]::MakeQuietFixture($true)
 if([V120ThemeControl]::Foreground($fixture)){
  [void](Record-State 'actual-owned-fullscreen-autoquiet-restores' 'original' $true 1)
  [void][V120ThemeControl]::CloseFixture($fixture);$script:fixture=[V120ThemeControl]::MakeQuietFixture($false)
  if([V120ThemeControl]::Foreground($fixture)){[void](Record-State 'leave-actual-fullscreen-restores-theme' 'theme' $true 1);$result.quiet='PASS'}
  else{$result.quiet='UNTESTED_HOST_FOREGROUND_LEAVE'}
 }else{$result.quiet='UNTESTED_HOST_FOREGROUND'}
 if($fixture -ne [IntPtr]::Zero){[void][V120ThemeControl]::CloseFixture($fixture);$script:fixture=[IntPtr]::Zero}
 if(![V120ThemeControl]::Event($p,$exe,14,0)){throw 'quiet-disable event failed'}
 [void](Record-State 'quiet-disabled-active-theme' 'theme' $true 1)
 # A synthetic WM_DISPLAYCHANGE exercises the production path only; this
 # must not be described as physical mixed-DPI or real monitor switching.
 if(![V120ThemeControl]::DisplayEvent($p,$exe)){throw 'synthetic display-event failed'}
 [void](Record-State 'synthetic-display-event-remains-themed' 'theme' $true 1)
 User-Recover
 $cycles=[Collections.Generic.List[object]]::new()
 for($i=1;$i -le 3;$i++){User-Enable $true;User-Recover;$cycles.Add((Own-Resources $p $exe))}
 $result.repeat_recovery_resources=$cycles
 foreach($k in @('main_gdi','main_user','guard_gdi','guard_user')){if($cycles[-1][$k] -gt $cycles[0][$k]+1){throw "sustained GUI resource growth $k after repeated restore"}}
 User-Enable $true
 Add-Row (Finish-Exit $p $exe $base $reg $false);$script:p=$null
 Assert-NoPending 'normal exit active theme';$result.default_scheme='PASS'
}
function Custom-RolesFixture{
 # Actual isolated current user Scheme: explicit custom Arrow and IBeam
 # selected from DIFFERENT first-frame art (not a matching themed role).
 # Restore exact original registry type/existence/raw bytes in finally.
 $fArrow=Get-FixtureCursor $ArtDir 4 32
 $fBeam=Get-FixtureCursor $ArtDir 1 32
 foreach($name in @('Arrow','IBeam')){$script:customSaved+= [V120ThemeRegistry]::ReadValue($name)}
 $script:customChanged=$true
 [V120ThemeRegistry]::SetFixture('Arrow',$fArrow);[V120ThemeRegistry]::SetFixture('IBeam',$fBeam)
 if(![V120ThemeControl]::ReloadScheme()){throw 'actual custom scheme SPI load failed'}
 Start-Sleep -Milliseconds 200
 $script:base=Snap-Roles;$script:reg=Registry-Snapshot
 $d=@(Diff-Roles $initial $base)
 if((32512 -notin $d) -or (32513 -notin $d)){throw 'actual custom Arrow and IBeam fixture not observable'}
 Write-Evidence (Redact-Registry $reg) (Join-Path $root 'custom-scheme-type-path-hashes.json')
 Add-Row ([ordered]@{stage='real-custom-scheme-installed-by-harness';changed_roles=$d;scheme=$base;registry_sha256=$reg.sha256})
 $script:profile=New-Profile $root 'custom-profile';$script:p=Start-Owned $exe $profile
 Open-AppSettings
 [void](Record-State 'actual-custom-original' 'original' $false 1)
 User-Enable $true
 # Strong kill main while actual recovery guard remains. No QA SPI
 # recovery is used to satisfy this test.
 $exit=Finish-Exit $p $exe $base $reg $true;Add-Row $exit;$script:p=$null
 if($exit.guard_pids.Count -ne 1){throw 'main crash test missing actual guard child'}
 $crashBackup=Verify-PendingBackup $profile $contract $reg $root 'after-real-guard-crash-recovery';Add-Row ([ordered]@{stage='guard-recovered-native-scheme-durable-ack-pending';backup=$crashBackup})
 $result.candidate_guard_crash='PASS';$result.custom_scheme='PASS'
 $script:p=Start-Owned $exe $profile;Open-AppSettings
 [void](Record-State 'actual-new-startup-acks-recovery-no-auto-theme' 'original' $false 1)
 Assert-NoPending 'startup acknowledgement of guard recovery'
 Add-Row (Finish-Exit $p $exe $base $reg $false);$script:p=$null
 # A true double-loss test uses a real active backup. If the application
 # notices guard loss before both are terminated, retain that natural
 # recovery evidence and explicitly label the fallback pending fixture.
 Start-OwnedAgain $profile
}
function Start-OwnedAgain($unused){
 $script:profile=New-Profile $root 'double-loss-profile'
 $script:p=Start-Owned $exe $profile;Open-AppSettings
 User-Enable $true
 $pending=Capture-Pending $profile $contract $root 'before-double-loss'
 $gids=@(Children-Guard $p $exe);if($gids.Count -ne 1){throw 'actual double-loss fixture missing guard'}
 $g=Get-Process -Id $gids[0];[V120ThemeControl]::Verify($g,$exe);[V120ThemeControl]::Verify($p,$exe)
 # Terminate actual owned guard and immediately its parent, no other
 # processes or system protection bypass. Disposable hosted account only.
 $g.Kill();if(!$p.HasExited){$p.Kill()};if(!$p.WaitForExit(10000) -or !$g.WaitForExit(10000)){throw 'owned double-loss termination failed'}
 $script:p=$null
 $pendingStill=Test-Pending $profile $contract
 $actualUnrestored=!(Scheme-Same $base (Snap-Roles))
 $script:result.double_loss_fixture=if($pendingStill -and $actualUnrestored){'actual-both-process-loss-unrestored'}elseif($pendingStill){'real-guard-loss-restored-original-pending-ack'}else{'actual-backup-replay-after-natural-recovery'}
 if(!$pendingStill){Replay-PendingForFixture $profile $contract $pending}
 # Next launch must see the durable pending record and recover before
 # allowing theme installation. The persisted selection safety contract
 # is provided by final product; never forge a passed restart.
 $script:p=Start-Owned $exe $profile;Open-AppSettings
 $expectedEnabled=[bool]$contract.restart_after_stale_backup_enabled
 [void](Record-State 'real-restart-after-pending-backup' 'original' $expectedEnabled 1)
 Assert-NoPending 'startup stale recovery'
 Add-Row (Finish-Exit $p $exe $base $reg $false);$script:p=$null
 $result.double_crash_restart=if($pendingStill -and $actualUnrestored){'PASS_ACTUAL_DOUBLE_LOSS'}elseif($pendingStill){'PASS_ACTUAL_PENDING_ACK; UNRESTORED_DOUBLE_LOSS_NOT_OBSERVED'}else{'PASS_PENDING_REPLAY; ACTUAL_DOUBLE_LOSS_NOT_OBSERVED'}
}
function Conflict-ChoicesFixture{
 # Real external change after successful active theme. Only our two
 # disposable current-scheme keys are touched; no product registry edits
 # unless the user explicitly chooses Restore the saved original scheme.
 $script:profile=New-Profile $root 'conflict-profile'
 $script:p=Start-Owned $exe $profile;Open-AppSettings
 $originalCustomBase=$base;$originalCustomRegistry=$reg
 $beamBefore=[V120ThemeRegistry]::ReadValue('IBeam')
 $arrowBefore=[V120ThemeRegistry]::ReadValue('Arrow')
 User-Enable $true
 [V120ThemeRegistry]::SetFixture('IBeam',(Get-FixtureCursor $ArtDir 0 32))
 if(![V120ThemeControl]::ReloadScheme()){throw 'test-owned external scheme change failed'}
 Start-Sleep -Milliseconds 250
 $externalBase=Snap-Roles;$externalReg=Registry-Snapshot
 if((Scheme-Same $base $externalBase) -or $externalReg.sha256 -eq $reg.sha256){throw 'test external scheme change was not visible'}
 Click-ThemeControl $p $exe $script:ui $true
 $m=Wait-Modal $p $exe $contract 'conflict'
 if(!$m.HasYes -or !$m.HasNo -or !$m.HasCancel -or $m.DefaultButton -ne 2){throw 'actual conflict prompt unsafe, expected Yes/No/Cancel with default Cancel'}
 [V120ThemeControl]::Answer($p,$exe,$m,2)
 Start-Sleep -Milliseconds 200
 if(!(Scheme-Same $externalBase (Snap-Roles)) -or (Registry-Snapshot).sha256 -ne $externalReg.sha256 -or !(Read-Prefs $profile).enabled -or !(Test-Pending $profile $contract)){throw 'Cancel conflict changed newer scheme or lost pending record/settings'}
 Add-Row ([ordered]@{stage='conflict-real-Cancel-preserves-current-scheme-and-journal';external_registry_sha256=$externalReg.sha256})
 Click-ThemeControl $p $exe $script:ui $true
 $m=Wait-Modal $p $exe $contract 'conflict'
 [V120ThemeControl]::Answer($p,$exe,$m,7)
 $script:base=$externalBase;$script:reg=$externalReg
 [void](Record-State 'conflict-No-KeepCurrent-real-choice' 'original' $false 1)
 Assert-NoPending 'Keep Current acknowledgement'
 # Start a distinct activation against the kept scheme, externally
 # replace another role, then explicitly restore the saved scheme.
 User-Enable $true
 [V120ThemeRegistry]::SetFixture('Arrow',(Get-FixtureCursor $ArtDir 6 32))
 if(![V120ThemeControl]::ReloadScheme()){throw 'second test-owned external scheme change failed'}
 Start-Sleep -Milliseconds 200
 $other=Registry-Snapshot
 if($other.sha256 -eq $reg.sha256){throw 'second external change was not visible'}
 Click-ThemeControl $p $exe $script:ui $true
 $m=Wait-Modal $p $exe $contract 'conflict'
 if(!$m.HasYes -or !$m.HasNo -or !$m.HasCancel -or $m.DefaultButton -ne 2){throw 'second actual conflict prompt invalid'}
 [V120ThemeControl]::Answer($p,$exe,$m,6)
 [void](Record-State 'conflict-Yes-restore-saved-original-real-choice' 'original' $false 1)
 Assert-NoPending 'Restore Original acknowledgement'
 Add-Row (Finish-Exit $p $exe $base $reg $false);$script:p=$null
 $result.conflict_choices='PASS_REAL_CANCEL_KEEP_CURRENT_RESTORE_ORIGINAL'
 # Restore our fixture edits to the baseline custom scheme for later
 # cases. This is explicitly fixture cleanup, not product proof.
 [V120ThemeRegistry]::RestoreFixture($beamBefore);[V120ThemeRegistry]::RestoreFixture($arrowBefore)
 if(![V120ThemeControl]::ReloadScheme()){throw 'custom fixture post-conflict restore failed'}
 Start-Sleep -Milliseconds 200
 $script:base=$originalCustomBase;$script:reg=$originalCustomRegistry
 if(!(Scheme-Same $base (Snap-Roles))){throw 'fixture post-conflict custom baseline mismatch'}
 [void](Assert-Registry $reg)
}
function Backup-BlockedFixture{
 # Deliberately block only the candidate's own recovery path in a fresh
 # isolated profile. This is a real filesystem obstruction, not a claim
 # that every true Windows ACL error was reproduced. Native injected
 # access-denied and transaction failures are separate unit tests.
 $script:profile=New-Profile $root 'blocked-recovery-profile'
 $script:p=Start-Owned $exe $profile;Open-AppSettings
 Block-PendingPath $profile $contract
 $before=Read-Prefs $profile
 Click-ThemeControl $p $exe $script:ui
 $m=Wait-Modal $p $exe $contract 'confirm'
 if(!$m.HasCancel -or $m.DefaultButton -ne 2){throw 'backup-blocked confirmation lacks default Cancel'}
 [V120ThemeControl]::Answer($p,$exe,$m,1)
 $err=Wait-Modal $p $exe $contract 'backup_failure'
 Add-Row ([ordered]@{stage='real-owned-backup-path-error';actual_dialog=$err.Title+': '+$err.Body})
 if(!(Scheme-Same $base (Snap-Roles))){throw 'failed backup changed system cursor state'}
 [void](Assert-Registry $reg)
 [V120ThemeControl]::Answer($p,$exe,$err,1)
 [void](Record-State 'blocked-persistent-backup-fails-closed' 'original' $false 1)
 Unblock-PendingFixture $profile $contract
 Add-Row (Finish-Exit $p $exe $base $reg $false);$script:p=$null
 $result.permissions_failure='PASS_REAL_PATH_OBSTRUCTION; TRUE_ACL_DENIAL_SEPARATE_NATIVE_TEST'
}
try{
 $initial=Snap-Roles;Check-AllRolesObservable $initial;$originalReg=Registry-Snapshot
 Write-Evidence (Redact-Registry $originalReg) (Join-Path $root 'original-registered-scheme-type-path-hashes.json')
 Old-LaserBaseline
 Default-RolesFixture
 Custom-RolesFixture
 Conflict-ChoicesFixture
 # Still custom registered scheme. This also proves error path does not
 # fall back to hard-coded Windows default.
 Backup-BlockedFixture
 $result.status='PASS'
}catch{
 if($result.status -notlike 'UNTESTED_HOSTED_*'){$result.status='FAIL'}
 $result.error=$_.Exception.Message
 if($result.status -eq 'FAIL'){throw}
 Write-Host ("Hosted ARM actual desktop/role limitation: "+$result.error)
}finally{
 if($fixture -ne [IntPtr]::Zero){try{[void][V120ThemeControl]::CloseFixture($fixture)}catch{}}
 if($p -and !$p.HasExited){
  try{
   # Only an already inspected and matching owned modal may be answered
   # during a case. Cleanup terminates the owned candidate if a new modal
   # prevents close; actual guard then handles restoration.
   $owned=[V120ThemeControl]::Image($p);if($owned -eq $exe -or $owned.StartsWith((Join-Path $root 'old-release')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){[void][V120ThemeControl]::Close($p,$owned)}
  }catch{}
  if(!$p.HasExited){try{$owned=[V120ThemeControl]::Image($p);if($owned -eq $exe -or $owned.StartsWith((Join-Path $root 'old-release')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){[V120ThemeControl]::Verify($p,$owned);$p.Kill();[void]$p.WaitForExit(10000)}}catch{}}
 }
 if($customChanged){
  try{
   foreach($v in $customSaved){[V120ThemeRegistry]::RestoreFixture($v)}
   if(![V120ThemeControl]::ReloadScheme()){throw 'exact fixture restoration SPI failed'}
   Start-Sleep -Milliseconds 200
  }catch{$result.status='FAIL';$result.registry_restore_error=$_.Exception.Message}
 }
 if($initial){
  try{
   $now=Snap-Roles
   if(!(Scheme-Same $initial $now)){
    $result.emergency_cleanup_used=$true
    [void][V120ThemeControl]::ReloadScheme();Start-Sleep -Milliseconds 200;$now=Snap-Roles
   }
   $result.final_roles_exact=Scheme-Same $initial $now
   $r=Registry-Snapshot;$result.final_raw_registry_and_file_paths_exact=$r.sha256 -eq $originalReg.sha256
   Write-Evidence (Redact-Registry $r) (Join-Path $root 'final-registered-scheme-type-path-hashes.json')
   if(!$result.final_roles_exact -or !$result.final_raw_registry_and_file_paths_exact -or $result.emergency_cleanup_used){$result.status='FAIL';$result.final_restore_error='original raw registry/path/files or native roles differed; emergency cleanup is not a product pass'}
  }catch{$result.status='FAIL';$result.final_restore_error=$_.Exception.Message}
 }
 $env:LOCALAPPDATA=$saved
 Write-Evidence $result (Join-Path $root 'summary.json')
 Write-Host ("V120_SAFE_LIFECYCLE "+($result|ConvertTo-Json -Depth 6 -Compress))
 if($result.status -eq 'FAIL'){throw 'real lifecycle failed; inspect raw evidence'}
}
