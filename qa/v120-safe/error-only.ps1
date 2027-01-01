[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$ContractPath,[Parameter(Mandatory)][string]$OutDir)
. (Join-Path $PSScriptRoot 'common.ps1')
. (Join-Path $PSScriptRoot 'recovery-proof.ps1')
if((Confirm-Arch) -ne 'x64'){throw 'target only previously incomplete x64 error operation'}
$exe=(Resolve-Path -LiteralPath $Exe).Path;$proof=Assert-ExactBuild $exe $BuildProof
$contract=Get-Content -Raw -LiteralPath $ContractPath|ConvertFrom-Json
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'exclusive error proof directory'}
New-Item -ItemType Directory $root|Out-Null
$saved=$env:LOCALAPPDATA;$initial=Snap-Roles;Check-AllRolesObservable $initial;$reg=Registry-Snapshot
$result=[ordered]@{source=$proof.source_commit;exe_sha256=$proof.exe.sha256;status='RUNNING';blocked_path='UNTESTED';actual_acl_denied='UNTESTED';actual_errors_observed=$false;acl_restored_exact=$false;final_roles_exact=$false;final_registry_exact=$false;emergency_cleanup_used=$false;rows=[Collections.Generic.List[object]]::new()}
$p=$null;$profile=$null;$blocked=$false;$aclChanged=$false;$originalAcl=$null;$aclPath=$null;$originalSddl=$null;$ownDir=$false
function Add-Row($obj){$result.rows.Add($obj);Write-Host ("V120_ERROR_ONLY "+($obj|ConvertTo-Json -Depth 20 -Compress))}
function Start-Fixture([string]$name){
 $script:profile=New-Profile $root $name
 $script:p=Start-Owned $exe $profile
 if(!(Wait-Control $p $exe)){throw 'actual x64 application unavailable'}
 $script:ui=Invoke-MenuSettings $p $exe
}
function Test-ActualError([string]$kind,[string]$mustMatch){
 $before=Read-Prefs $profile
 Click-ThemeControl $p $exe $script:ui
 $modal=Wait-Modal $p $exe $contract 'confirm'
 if(!$modal.HasCancel -or !$modal.HasOk -or $modal.DefaultButton -ne 2){throw 'actual opt-in confirmation unsafe'}
 if(!(Scheme-Same $initial (Snap-Roles)) -or (Read-Prefs $profile).sha256 -ne $before.sha256){throw 'pre-confirmation mutation on blocked recovery path'}
 [V120ThemeControl]::Answer($p,$exe,$modal,1)
 $err=Wait-Modal $p $exe $contract 'backup_failure'
 if($mustMatch -and $err.Body -notmatch $mustMatch){throw "actual expected $kind error reason not observed: "+$err.Body}
 if(!(Scheme-Same $initial (Snap-Roles))){throw 'actual recovery failure mutated native pointers'}
 [void](Assert-Registry $reg)
 if((Read-Prefs $profile).enabled){throw 'actual failed opt-in persisted enable'}
 $result.actual_errors_observed=$true
 $row=[ordered]@{stage=$kind;error_title=$err.Title;error_body=$err.Body;actual_visible_semantic_buttons=$err.Buttons;native_roles_17_unchanged=$true;raw_registry_and_paths_unchanged=$true;persisted_theme_off=$true;operable_ok_button=$false}
 # The known actual error modal can only be dismissed using its real
 # visible semantic native Button; no hidden control or global keyboard.
 try{
  if(!$err.HasOk -or $err.HasCancel -or $err.HasYes -or $err.HasNo){throw 'actual standard error modal has no unambiguous OK native button'}
  [V120ThemeControl]::Answer($p,$exe,$err,1);$row.operable_ok_button=$true
  [void](Wait-State $p $exe $profile $initial $reg ($kind+'-after-real-OK') 'original' $false 1)
 }catch{$row.operability_error=$_.Exception.Message}
 Add-Row $row
 return $row
}
function Stop-Fixture($row){
 if($p -and !$p.HasExited){
  if($row.operable_ok_button){
   Add-Row (Finish-Exit $p $exe $initial $reg $false)
  }else{
   # Fail closed was observed already. If a standard error dialog cannot
   # be closed by our hosted harness, terminate only this owned product
   # process. This is cleanup, never a 'passed' error-button interaction.
   $g=@(Children-Guard $p $exe);[V120ThemeControl]::Verify($p,$exe);$p.Kill()
   if(!$p.WaitForExit(10000)){throw 'owned error fixture termination failed'}
   foreach($id in $g){if(!(Wait-GuardExit $id $exe)){throw 'owned error guard cleanup timed out'}}
   if(!(Scheme-Same $initial (Snap-Roles))){throw 'error fixture cleanup did not preserve original roles'}
   [void](Assert-Registry $reg)
  }
 }
 $script:p=$null
}
try{
 if(Test-Pending $profile $contract){throw 'pre-existing recovery journal; no QA fixture mutation'}
 Start-Fixture 'blocked-recovery-path'
 Block-PendingPath $profile $contract;$blocked=$true
 $row=Test-ActualError 'real-path-obstruction' 'unexpected file type'
 Unblock-PendingFixture $profile $contract;$blocked=$false
 Stop-Fixture $row
 $result.blocked_path=if($row.operable_ok_button){'PASS'}else{'PASS_FAIL_CLOSED; ERROR_OK_OPERABILITY_UNTESTED'}
 # Only this disposable runner's dedicated actual recovery directory. A
 # real temporary deny-create ACL applies to CURRENT SID, not user-owned
 # local computer, not parent LocalAppData, not other application data.
 # Restore exact captured descriptor in finally, always.
 Start-Fixture 'actual-acl-denied-recovery'
 $pending=Recovery-Path $profile $contract;$aclPath=Split-Path $pending
 if(!(Test-Path -LiteralPath $aclPath)){New-Item -ItemType Directory $aclPath|Out-Null;$ownDir=$true}
 if(Test-Pending $profile $contract){throw 'ACL fixture refuses existing recovery record'}
 if(@(Get-ChildItem -Force -LiteralPath $aclPath).Count -ne 0){throw 'ACL fixture refuses non-empty dedicated recovery directory'}
 $originalAcl=Get-Acl -LiteralPath $aclPath;$originalSddl=$originalAcl.Sddl
 $acl=Get-Acl -LiteralPath $aclPath
 $sid=[Security.Principal.WindowsIdentity]::GetCurrent().User
 $rights=[Security.AccessControl.FileSystemRights]([int][Security.AccessControl.FileSystemRights]::CreateFiles -bor [int][Security.AccessControl.FileSystemRights]::CreateDirectories)
 $rule=[Security.AccessControl.FileSystemAccessRule]::new($sid,$rights,[Security.AccessControl.InheritanceFlags]::None,[Security.AccessControl.PropagationFlags]::None,[Security.AccessControl.AccessControlType]::Deny)
 $acl.AddAccessRule($rule);$aclChanged=$true;Set-Acl -LiteralPath $aclPath -AclObject $acl
 # Verify the intended restriction actually applies to this same user.
 $sentinel=Join-Path $aclPath ('only-qa-acl-'+[guid]::NewGuid().ToString('N')+'.tmp');$realDenied=$false
 try{$f=[IO.FileStream]::new($sentinel,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None);$f.Dispose();Remove-Item -LiteralPath $sentinel}catch{$failure=$_.Exception;while($failure){if($failure -is [UnauthorizedAccessException]){$realDenied=$true;break};$failure=$failure.InnerException};if(!$realDenied){throw}}
 if(!$realDenied){throw 'actual current-user ACL did not deny file creation; do not claim AccessDenied'}
 Add-Row ([ordered]@{stage='actual-current-SID-denied-create-in-exclusive-recovery-directory';actual_denial_probe=$true;saved_acl_sha256=(Hash-Bytes ([Text.Encoding]::UTF8.GetBytes($originalSddl)));parent_acl_unchanged=$true})
 $row=Test-ActualError 'real-ACL-AccessDenied' 'access is denied|access denied|os error 5'
 Set-Acl -LiteralPath $aclPath -AclObject $originalAcl;$aclChanged=$false
 $result.acl_restored_exact=(Get-Acl -LiteralPath $aclPath).Sddl -ceq $originalSddl
 if(!$result.acl_restored_exact){throw 'original dedicated recovery directory ACL mismatch'}
 Stop-Fixture $row
 $result.actual_acl_denied=if($row.operable_ok_button){'PASS_REAL_ACCESS_DENIED'}else{'PASS_REAL_ACCESS_DENIED; ERROR_OK_OPERABILITY_UNTESTED'}
 $result.status=if($result.blocked_path -eq 'PASS' -and $result.actual_acl_denied -eq 'PASS_REAL_ACCESS_DENIED'){'PASS'}else{'PARTIAL_ERROR_OK_UNTESTED'}
}catch{$result.status='FAIL';$result.error=$_.Exception.Message;throw}
finally{
 if($aclChanged -and $originalAcl){
  try{Set-Acl -LiteralPath $aclPath -AclObject $originalAcl;$result.acl_restored_exact=(Get-Acl -LiteralPath $aclPath).Sddl -ceq $originalSddl;if(!$result.acl_restored_exact){$result.status='FAIL'}}catch{$result.status='FAIL';$result.acl_restore_error=$_.Exception.Message}
 }
 if($blocked){try{Unblock-PendingFixture $profile $contract}catch{$result.status='FAIL';$result.path_fixture_cleanup_error=$_.Exception.Message}}
 if($p -and !$p.HasExited){try{[void][V120ThemeControl]::Close($p,$exe)}catch{};if(!$p.HasExited){try{[V120ThemeControl]::Verify($p,$exe);$p.Kill();[void]$p.WaitForExit(10000)}catch{}}}
 if($ownDir -and (Test-Path -LiteralPath $aclPath) -and @(Get-ChildItem -Force -LiteralPath $aclPath).Count -eq 0){Remove-Item -LiteralPath $aclPath}
 if(!(Scheme-Same $initial (Snap-Roles))){$result.emergency_cleanup_used=$true;[void][V120ThemeControl]::ReloadScheme();Start-Sleep -Milliseconds 200}
 $result.final_roles_exact=Scheme-Same $initial (Snap-Roles);$result.final_registry_exact=(Registry-Snapshot).sha256 -eq $reg.sha256
 if(!$result.final_roles_exact -or !$result.final_registry_exact -or $result.emergency_cleanup_used -or (Test-Pending $profile $contract)){$result.status='FAIL'}
 $env:LOCALAPPDATA=$saved;Write-Evidence $result (Join-Path $root 'summary.json')
 Write-Host ("V120_ERROR_ONLY_SUMMARY "+($result|ConvertTo-Json -Depth 12 -Compress))
 if($result.status -eq 'FAIL'){throw 'targeted actual error/ACL proof failed'}
}
