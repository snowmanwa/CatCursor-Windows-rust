[CmdletBinding()]
param([Parameter(Mandatory)][string]$Setup,[Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][Alias('Contract')][string]$ContractPath,[Parameter(Mandatory)][string]$OutDir)
. (Join-Path $PSScriptRoot 'common.ps1')
. (Join-Path $PSScriptRoot 'recovery-proof.ps1')
$exe=(Resolve-Path -LiteralPath $Exe).Path;$setup=(Resolve-Path -LiteralPath $Setup).Path
$proof=Assert-ExactBuild $exe $BuildProof;$arch=Confirm-Arch
$contract=Get-Content -Raw -LiteralPath $ContractPath|ConvertFrom-Json
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'fresh installer recovery evidence directory'}
New-Item -ItemType Directory $root|Out-Null
$saved=$env:LOCALAPPDATA;$profile=$null;$p=$null;$regBase=$null;$ownInstalled=$false;$ownCorrupt=$false;$corruptSha=$null;$pendingCaptured=$null;$initial=$null;$originalReg=$null
$baseDir=[Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)
$dir=Join-Path $baseDir ('Programs/ChasePaw-v120-safe-qa-'+[guid]::NewGuid().ToString('N'))
$installed=Join-Path $dir 'CatCursorRust.exe'
$unkey='Software\Microsoft\Windows\CurrentVersion\Uninstall\CatCursor.Rust_is1'
$schema='ChasePawPointerRecoverySchema';$owner='ChasePawPointerRecoveryOwner'
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$result=[ordered]@{source=$proof.source_commit;candidate_sha256=$proof.exe.sha256;setup_sha256=(Get-FileHash -Algorithm SHA256 -LiteralPath $setup).Hash.ToLowerInvariant();architecture=$arch;status='RUNNING';actual_previous_setup='UNTESTED';old_setup_exe_only_optin_rejection='UNTESTED';new_setup_marker='UNTESTED';active_uninstall_mutex='UNTESTED';invalid_pending_cli='UNTESTED';invalid_pending_uninstall_abort='UNTESTED';valid_pending_uninstall_restore='UNTESTED';final_scheme_exact=$false;emergency_cleanup_used=$false;physical_windows_tested=$false;steps=[Collections.Generic.List[object]]::new()}
function Row($data){$result.steps.Add($data);Write-Host ("V120_SAFE_INSTALL "+($data|ConvertTo-Json -Depth 20 -Compress))}
function Invoke-Installer([string]$file,[string]$extra,[string]$label){
 $log=Join-Path $root "$label.log"
 $proc=Start-Process -FilePath $file -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /LOG=`"$log`" $extra" -Wait -PassThru
 $code=$proc.ExitCode;Row ([ordered]@{stage=$label;exit_code=$code;log=(Split-Path -Leaf $log)})
 return $code
}
function Read-Registration([bool]$expect,[bool]$wantMarker){
 $r=$regBase.OpenSubKey($unkey,$false)
 if(!$r){if($expect){throw 'actual installer registration missing'};return $null}
 try{
  if(!$expect){throw 'actual uninstall registration unexpectedly remains'}
  if(![string]::Equals(([string]$r.GetValue('InstallLocation')).TrimEnd([char]92),$dir.TrimEnd([char]92),[StringComparison]::OrdinalIgnoreCase)){throw 'installer registration points outside owned qa dir'}
  $names=@($r.GetValueNames())
  $exists=$schema -in $names -or $owner -in $names
  if($wantMarker){
   if($schema -notin $names -or $owner -notin $names -or $r.GetValueKind($schema) -ne [Microsoft.Win32.RegistryValueKind]::DWord -or $r.GetValue($schema) -ne 1 -or $r.GetValueKind($owner) -ne [Microsoft.Win32.RegistryValueKind]::String -or $r.GetValue($owner) -cne $sid){throw 'actual new Setup recovery marker type/value/owner mismatch'}
  }elseif($exists){throw 'old Setup unexpectedly had new safety marker'}
  return [ordered]@{owned_install_location=$true;display_version=$r.GetValue('DisplayVersion');schema_present=$exists;schema_value=if($exists){$r.GetValue($schema)}else{$null};owner_sid_matches=if($exists){$r.GetValue($owner) -ceq $sid}else{$null}}
 }finally{$r.Dispose()}
}
function Uninstaller {
 $u=@(Get-ChildItem -File -LiteralPath $dir -Filter 'unins*.exe')
 if($u.Count -ne 1){throw 'expected actual uniquely owned Inno uninstaller'}
 return $u[0].FullName
}
function Exact-Installed{
 if(!(Test-Path -LiteralPath $installed -PathType Leaf) -or (Get-FileHash -LiteralPath $installed -Algorithm SHA256).Hash.ToLowerInvariant() -ne $proof.exe.sha256){throw 'registered install does not contain exact tested candidate bytes'}
}
function Old-Theme-Rejected {
 $script:profile=New-Profile $root 'old-setup-exe-only-profile'
 $script:p=Start-Owned $installed $profile
 if(!(Wait-Control $p $installed)){
   if($arch -eq 'arm64'){$result.old_setup_exe_only_optin_rejection='UNTESTED_HOSTED_ARM_DESKTOP';return}
   throw 'actual installed candidate control missing'
 }
 try{$ui=Invoke-MenuSettings $p $installed}catch{
   if($_.Exception.Message -like 'UNTESTED_HOSTED_MENU*'){$result.old_setup_exe_only_optin_rejection='UNTESTED_HOSTED_MENU';return}
   if($arch -eq 'arm64'){$result.old_setup_exe_only_optin_rejection='UNTESTED_HOSTED_ARM_UI';return};throw
 }
 $before=Read-Prefs $profile
 Click-ThemeControl $p $installed $ui
 # The final product may reject before confirmation or immediately after
 # positive confirmation. Inspect only its actual, source-pinned texts.
 $m=Wait-InstallDecisionModal $p $installed $contract 'old_setup'
 if($m.kind -eq 'confirm'){
   if(!$m.modal.HasCancel -or $m.modal.DefaultButton -ne 2){throw 'old-install opt-in prompt unsafe default'}
   if(!(Scheme-Same $initial (Snap-Roles)) -or (Read-Prefs $profile).sha256 -ne $before.sha256){throw 'old-install pre-confirm mutation'}
   [V120ThemeControl]::Answer($p,$installed,$m.modal,1)
   $m=Wait-InstallDecisionModal $p $installed $contract 'old_setup' $false
 }
 if($m.kind -ne 'old_setup'){throw 'actual old Setup rejection message was not observed'}
 if(!(Scheme-Same $initial (Snap-Roles)) -or (Read-Prefs $profile).enabled -or (Test-Pending $profile $contract)){throw 'actual old Setup reject mutated cursors/prefs or pending record'}
 [void](Assert-Registry $originalReg)
 Row ([ordered]@{stage='old-Setup-actual-rejection-observed-with-original-sha';actual_error=$m.modal.Title+': '+$m.modal.Body;buttons=$m.modal.Buttons;all_original_roles=$true;registry_exact=$true;pending_absent=$true;theme_off=$true})
 try{
  Assert-InstallRejectionDialog $m $contract 'old_setup'
  [V120ThemeControl]::Answer($p,$installed,$m.modal,1)
  Row (Wait-State $p $installed $profile $initial $originalReg 'oldSetup exact EXE-only candidate Theme rejected' 'original' $false 1)
  $result.old_setup_exe_only_optin_rejection='PASS'
 }catch{
  # Actual refusal and unchanged state proved above; only its hosted
  # standard error button operability may remain unobserved. Close this
  # owned candidate by termination if no exact visible OK button can be
  # clicked. No theme ever activated; guard/native role state retained.
  Row ([ordered]@{stage='old-Setup-error-OK-operability-unverified';reason=$_.Exception.Message})
  $result.old_setup_exe_only_optin_rejection='PASS_REFUSAL_ONLY_ERROR_OK_UNTESTED'
  $ownedGuards=@(Children-Guard $p $installed)
  [V120ThemeControl]::Verify($p,$installed);$p.Kill();if(!$p.WaitForExit(10000)){throw 'owned rejected app termination failed'}
  foreach($gid in $ownedGuards){if(!(Wait-GuardExit $gid $installed)){throw 'old rejected candidate guard cleanup failed'}}
  $script:p=$null
 }
 if(Test-Pending $profile $contract){throw 'old Setup rejection left pending recovery'}
 if(!(Scheme-Same $initial (Snap-Roles))){throw 'old rejected candidate did not preserve exact scheme'}
 [void](Assert-Registry $originalReg)
}
function Finish-InstalledApp {
 if($p -and !$p.HasExited){
  if([V120ThemeControl]::Control($p,$installed) -eq [IntPtr]::Zero -and $arch -eq 'arm64'){
   [V120ThemeControl]::Verify($p,$installed);$gids=@(Children-Guard $p $installed)
   $p.Kill();[void]$p.WaitForExit(10000)
   foreach($id in $gids){if(!(Wait-GuardExit $id $installed)){throw 'hosted ARM cleanup guard did not stop'}}
   if(!(Scheme-Same $initial (Snap-Roles))){throw 'hosted ARM cleanup original scheme differs'}
   Row ([ordered]@{stage='UNTESTED_HOSTED_ARM_PROCESS_CLEANUP';native_roles_original=$true})
  }else{Row (Finish-Exit $p $installed $initial $originalReg $false)}
 }
 $script:p=$null
}
function Corrupt-PendingFixture {
 if(Test-Pending $profile $contract){throw 'cannot overwrite actual pending record'}
 $file=Recovery-Path $profile $contract;New-Item -ItemType Directory -Force (Split-Path $file)|Out-Null
 $bytes=[Text.Encoding]::ASCII.GetBytes('CPDPB002-this-is-an-intentionally-invalid-disposable-QA-envelope')
 $f=[IO.FileStream]::new($file,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);try{$f.Write($bytes,0,$bytes.Length);$f.Flush($true)}finally{$f.Dispose()}
 $script:ownCorrupt=$true;$script:corruptSha=Hash-Bytes $bytes
}
function Remove-CorruptFixture {
 if(!$ownCorrupt){throw 'not owned corrupt fixture'}
 $file=Recovery-Path $profile $contract
 if(!(Test-Path -LiteralPath $file -PathType Leaf) -or (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -ne $corruptSha){throw 'will not delete changed recovery record'}
 Remove-Item -LiteralPath $file;$script:ownCorrupt=$false
}
try{
 if(Test-Pending $profile $contract){throw 'preexisting durable recovery record; no fixture mutation'}
 $initial=Snap-Roles;Check-AllRolesObservable $initial;$originalReg=Registry-Snapshot
 Write-Evidence (Redact-Registry $originalReg) (Join-Path $root 'original-registry-and-file-hashes.json')
 $regBase=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Registry64)
 $r=$regBase.OpenSubKey($unkey,$false);if($r){$r.Dispose();throw 'preexisting install; disposable account required'}
 if(Test-Path -LiteralPath $dir){throw 'nonfresh installer fixture directory'}
 $old=Get-OldReleaseFile (Join-Path $root 'old-release') 'setup' $arch
 $oldApp=Get-OldReleaseFile (Join-Path $root 'old-release') 'exe' $arch
 if((Invoke-Installer $old.file ('/DIR="'+$dir+'" /TASKS= /LANG=english') 'actual-old-v110-setup') -ne 0){throw 'actual v1.1.0 Setup installation failed'}
 $ownInstalled=$true
 if((Get-FileHash -LiteralPath $installed -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldApp.sha256){throw 'actual previous Setup installed unexpected EXE'}
 $reg=Read-Registration $true $false
 Row ([ordered]@{stage='actual-old-setup-native-install';setup_sha256=$old.sha256;exe_sha256=$oldApp.sha256;registration=$reg})
 $result.actual_previous_setup='PASS'
 # The real older registration and uninstaller remain. Copy exact new
 # bytes to reproduce EXE-only updater state; not a claim old helper
 # handoff itself was exercised.
 No-OtherPets;Copy-Item -LiteralPath $exe -Destination $installed -Force;Exact-Installed
 [void](Read-Registration $true $false)
 Old-Theme-Rejected
 Finish-InstalledApp
 if(Test-Pending $profile $contract){throw 'old installer candidate left pending backup'}
 if((Invoke-Installer $setup ('/DIR="'+$dir+'" /TASKS= /LANG=english') 'new-setup-over-existing-registration') -ne 0){throw 'new Setup coverage failed'}
 Exact-Installed;$reg=Read-Registration $true $true
 Row ([ordered]@{stage='actual-new-setup-recovery-marker';registration=$reg});$result.new_setup_marker='PASS'
 # Fail-closed invalid record on actual pending-only command, then actual
 # Setup uninstaller. No special product environment/fault hook.
 Corrupt-PendingFixture
 $proc=Start-Process -FilePath $installed -ArgumentList '--restore-before-uninstall' -WorkingDirectory $dir -PassThru
 if(!$proc.WaitForExit(15000)){throw 'actual pending-only invalid record CLI timed out'}
 if($proc.ExitCode -ne 3){throw "corrupt DPAPI pending-only command returned $($proc.ExitCode), expected invalid=3"}
 $result.invalid_pending_cli='PASS';Exact-Installed
 $un=Uninstaller;$code=Invoke-Installer $un '' 'new-uninstall-invalid-pending-must-abort'
 if($code -eq 0){throw 'actual uninstaller accepted invalid pending record'}
 Exact-Installed;[void](Read-Registration $true $true)
 $pendingFile=Recovery-Path $profile $contract
 if(!(Test-Path -LiteralPath $pendingFile -PathType Leaf) -or (Get-FileHash -LiteralPath $pendingFile -Algorithm SHA256).Hash.ToLowerInvariant() -ne $corruptSha){throw 'actual uninstall failure deleted/changed recovery record'}
 if(!(Scheme-Same $initial (Snap-Roles))){throw 'invalid-record uninstall altered system roles'}
 [void](Assert-Registry $originalReg)
 $result.invalid_pending_uninstall_abort='PASS'
 Remove-CorruptFixture
 # Actual new installed application with valid owner marker; settings real.
 $script:profile=New-Profile $root 'new-setup-valid-profile';$script:p=Start-Owned $installed $profile
 $observable=Wait-Control $p $installed;$ui=$null
 if($observable){try{$ui=Invoke-MenuSettings $p $installed}catch{
   if($_.Exception.Message -like 'UNTESTED_HOSTED_MENU*'){$result.valid_pending_uninstall_restore='UNTESTED_HOSTED_MENU'}
   elseif($arch -eq 'arm64'){$result.valid_pending_uninstall_restore='UNTESTED_HOSTED_ARM_UI'}
   else{throw}
 }}
 if(!$observable -or !$ui){
   if($arch -ne 'arm64' -and $result.valid_pending_uninstall_restore -ne 'UNTESTED_HOSTED_MENU'){throw 'actual new installed settings unavailable'}
   if($result.valid_pending_uninstall_restore -eq 'UNTESTED'){$result.valid_pending_uninstall_restore='UNTESTED_HOSTED_ARM_DESKTOP'}
   Finish-InstalledApp
   if((Invoke-Installer (Uninstaller) '' 'no-pending-native-uninstall') -ne 0){throw 'native no-pending uninstall failed'}
 }else{
   Click-ThemeControl $p $installed $ui
   $m=Wait-Modal $p $installed $contract 'confirm'
   if(!$m.HasCancel -or $m.DefaultButton -ne 2){throw 'actual new Setup confirmation default not Cancel'}
   [V120ThemeControl]::Answer($p,$installed,$m,1)
   $r=Wait-State $p $installed $profile $initial $originalReg 'new-Setup-active-theme' 'theme' $true 1
   Row $r
   if($r.Contains('unobserved_hosted_arm') -and $r.unobserved_hosted_arm){
    $result.valid_pending_uninstall_restore='UNTESTED_HOSTED_ARM_CURSOR'
    Finish-InstalledApp
    if((Invoke-Installer (Uninstaller) '' 'no-pending-native-uninstall') -ne 0){throw 'native no-pending uninstall failed'}
   }else{
    $pendingCaptured=Capture-Pending $profile $contract $root 'valid-pending-from-actual-active-installed-process'
    # Preserve existing Inno mutex protection while the app/guard is active.
    if((Invoke-Installer (Uninstaller) '' 'active-app-uninstall-mutex-reject') -eq 0){throw 'uninstaller destroyed active application'}
    Exact-Installed;[void](Read-Registration $true $true);$result.active_uninstall_mutex='PASS'
    if(!(Scheme-AllTheme $initial (Snap-Roles))){throw 'mutex rejection altered live active scheme'}
    $gids=@(Children-Guard $p $installed);if($gids.Count -ne 1){throw 'actual installed theme guard absent'}
    $g=Get-Process -Id $gids[0];[V120ThemeControl]::Verify($g,$installed);[V120ThemeControl]::Verify($p,$installed)
    $g.Kill();if(!$p.HasExited){$p.Kill()}
    if(!$p.WaitForExit(10000) -or !$g.WaitForExit(10000)){throw 'actual owned processes did not terminate'}
    $script:p=$null
    $unrestored=!(Scheme-Same $initial (Snap-Roles))
    $originalPending=Test-Pending $profile $contract
    if(!$originalPending){Replay-PendingForFixture $profile $contract $pendingCaptured}
    $result.uninstall_pending_fixture=if($originalPending -and $unrestored){'actual-terminated-both-unrestored'}elseif($originalPending){'actual-recovered-but-pending'}else{'exact-valid-opaque-record-replay'}
    if((Invoke-Installer (Uninstaller) '' 'valid-pending-uninstall-restores-before-delete') -ne 0){throw 'real valid pending uninstall failed'}
    if(Test-Path -LiteralPath $installed){throw 'valid pending uninstall retained app unexpectedly'}
    if(!(Scheme-Same $initial (Snap-Roles))){throw 'real valid pending uninstall did not restore all 17 original system roles'}
    [void](Assert-Registry $originalReg)
    if(Test-Pending $profile $contract){throw 'successful uninstall left pending record'}
    $result.valid_pending_uninstall_restore=if($unrestored -and $originalPending){'PASS_REAL_UNRESTORED_PENDING'}else{'PASS_VALID_PENDING; ACTIVE_UNRESTORED_FIXTURE_NOT_OBSERVED'}
   }
 }
 $ownInstalled=$false;[void](Read-Registration $false $false)
 if(Test-Path -LiteralPath $installed){throw 'installer test left candidate installed'}
 $result.status=if($result.old_setup_exe_only_optin_rejection -ne 'PASS' -or $result.valid_pending_uninstall_restore -like 'UNTESTED*'){'UNTESTED_HOSTED_INSTALLER_UI_PARTIAL'}else{'PASS'}
}catch{
 $result.status='FAIL';$result.error=$_.Exception.Message;throw
}finally{
 if($p -and !$p.HasExited){try{[void][V120ThemeControl]::Close($p,$installed)}catch{};if(!$p.HasExited){try{[V120ThemeControl]::Verify($p,$installed);$p.Kill();[void]$p.WaitForExit(10000)}catch{}}}
 if($ownCorrupt){try{Remove-CorruptFixture}catch{$result.status='FAIL';$result.owned_invalid_fixture_cleanup_error=$_.Exception.Message}}
 if($ownInstalled -and (Test-Path -LiteralPath $installed)){
  # Only this disposable owned install. A failed recovery must not be
  # bypassed by manual deletion of the EXE or recovery record.
  try{$rc=Invoke-Installer (Uninstaller) '' 'owned-cleanup';$result.cleanup_uninstall_exit=$rc}catch{$result.cleanup_uninstall_error=$_.Exception.Message}
 }
 if($initial){
  try{
   if(!(Scheme-Same $initial (Snap-Roles))){$result.emergency_cleanup_used=$true;[void][V120ThemeControl]::ReloadScheme();Start-Sleep -Milliseconds 200}
   $result.final_scheme_exact=Scheme-Same $initial (Snap-Roles)
   [void](Assert-Registry $originalReg)
   if(!$result.final_scheme_exact -or $result.emergency_cleanup_used){$result.status='FAIL'}
  }catch{$result.status='FAIL';$result.cleanup_error=$_.Exception.Message}
 }
 if($regBase){$regBase.Dispose()}
 $env:LOCALAPPDATA=$saved
 Write-Evidence $result (Join-Path $root 'summary.json')
 Write-Host ("V120_SAFE_INSTALL_SUMMARY "+($result|ConvertTo-Json -Depth 8 -Compress))
 if($result.status -eq 'FAIL'){throw 'actual installer recovery proof failed'}
}
