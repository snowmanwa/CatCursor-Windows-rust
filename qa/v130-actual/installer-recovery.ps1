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
$dir=Join-Path $baseDir ('Programs/ChasePaw-v130-settings-qa-'+[guid]::NewGuid().ToString('N'))
$installed=Join-Path $dir 'CatCursorRust.exe'
$unkey='Software\Microsoft\Windows\CurrentVersion\Uninstall\CatCursor.Rust_is1'
$schema='ChasePawPointerRecoverySchema';$owner='ChasePawPointerRecoveryOwner'
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$result=[ordered]@{source=$proof.source_commit;candidate_sha256=$proof.exe.sha256;setup_sha256=(Get-FileHash -Algorithm SHA256 -LiteralPath $setup).Hash.ToLowerInvariant();architecture=$arch;status='RUNNING';actual_previous_setup='UNTESTED';new_setup_marker='UNTESTED';invalid_pending_cli='UNTESTED';invalid_pending_uninstall_abort='UNTESTED';valid_pending_uninstall_restore='not repeated; original v1.2 exact unchanged installer/guard source and historical actual recovery evidence';final_scheme_exact=$false;emergency_cleanup_used=$false;physical_windows_tested=$false;steps=[Collections.Generic.List[object]]::new()}
function Row($data){$result.steps.Add($data);Write-Host ("V130_SETTINGS_INSTALL "+($data|ConvertTo-Json -Depth 20 -Compress))}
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
 if(Test-Pending $profile $contract){throw 'preexisting recovery record; do not overwrite'}
 $initial=Snap-Roles;Check-AllRolesObservable $initial;$originalReg=Registry-Snapshot
 Write-Evidence (Redact-Registry $originalReg) (Join-Path $root 'original-registry-path-hashes.json')
 $regBase=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Registry64)
 $r=$regBase.OpenSubKey($unkey,$false);if($r){$r.Dispose();throw 'preexisting install; hosted fresh user required'}
 if(Test-Path -LiteralPath $dir){throw 'nonfresh actual installer fixture'}
 $old=Get-OldReleaseFile (Join-Path $root 'old-release') setup $arch
 $oldApp=Get-OldReleaseFile (Join-Path $root 'old-release') exe $arch
 if((Invoke-Installer $old.file ('/DIR="'+$dir+'" /TASKS= /LANG=english') 'actual-old-v120-setup') -ne 0){throw 'actual original v1.2 Setup failed'}
 $ownInstalled=$true
 if((Get-FileHash -LiteralPath $installed -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldApp.sha256){throw 'actual old install EXE mismatch'}
 $oldreg=Read-Registration $true $true
 if($oldreg.display_version -ne '1.2.0'){throw 'old setup registration version mismatch'}
 Row @{stage='actual-old-setup-marker';registration=$oldreg;sha=$oldApp.sha256}
 $result.actual_previous_setup='PASS'
 No-OtherPets
 if((Invoke-Installer $setup ('/DIR="'+$dir+'" /TASKS= /LANG=english') 'new-setup-over-real-v120') -ne 0){throw 'actual v1.3 setup upgrade failed'}
 Exact-Installed;$newreg=Read-Registration $true $true
 if($newreg.display_version -ne '1.3.0'){throw 'new setup registration version mismatch'}
 Row @{stage='actual-new-setup-marker';registration=$newreg;sha=$proof.exe.sha256}
 $result.new_setup_marker='PASS'
 Corrupt-PendingFixture
 $pending=Recovery-Path $profile $contract
 $cli=Start-Process -FilePath $installed -ArgumentList '--restore-before-uninstall' -Wait -PassThru
 if($cli.ExitCode -ne 3 -or (Get-FileHash -LiteralPath $pending -Algorithm SHA256).Hash.ToLowerInvariant() -ne $corruptSha){throw "actual invalid recovery record CLI mismatch exit=$($cli.ExitCode)"}
 $result.invalid_pending_cli='PASS exit3 retains exact invalid fixture'
 Row @{stage='actual-invalid-pending-cli';exit_code=$cli.ExitCode;still_exact=$true}
 $u=Uninstaller
 $bad=Invoke-Installer $u '' 'actual-uninstall-must-abort-invalid-record'
 if($bad -eq 0){throw 'unsafe actual uninstall did not abort on invalid pending'}
 Exact-Installed;[void](Read-Registration $true $true)
 if((Get-FileHash -LiteralPath $pending -Algorithm SHA256).Hash.ToLowerInvariant() -ne $corruptSha){throw 'failed uninstall changed pending record'}
 if(!(Scheme-Same $initial (Snap-Roles))){throw 'invalid pending uninstall modified actual system pointers'}
 [void](Assert-Registry $originalReg)
 $result.invalid_pending_uninstall_abort='PASS nonzero, same EXE/registry and pending record retained'
 Remove-CorruptFixture
 if((Invoke-Installer (Uninstaller) '' 'actual-clean-uninstall-no-pending') -ne 0){throw 'actual clean uninstall failed'}
 $ownInstalled=$false
 if(Test-Path -LiteralPath $installed){throw 'actual uninstalled EXE not removed'}
 [void](Read-Registration $false $false)
 if(Test-Pending $profile $contract){throw 'actual clean uninstall still has pending file'}
 $result.status='PASS'
}catch{$result.status='FAIL';$result.error=$_.Exception.Message;throw}
finally{
 try{if($ownCorrupt){Remove-CorruptFixture}}catch{$result.status='FAIL';$result.fixture_cleanup_error=$_.Exception.Message}
 if($ownInstalled -and (Test-Path -LiteralPath $installed)){
   try{
    [void](Read-Registration $true $true)
    [void](Invoke-Installer (Uninstaller) '' 'fixture-cleanup-uninstall')
   }catch{$result.status='FAIL';$result.install_cleanup_error=$_.Exception.Message}
 }
 if($null -ne $regBase){$regBase.Dispose()}
 if($initial){
  try{
   $now=Snap-Roles
   $result.final_scheme_exact=(Scheme-Same $initial $now) -and (Registry-Snapshot).sha256 -eq $originalReg.sha256
   if(!$result.final_scheme_exact){$result.emergency_cleanup_used=$true;[void][V120ThemeControl]::ReloadScheme();$result.status='FAIL'}
  }catch{$result.status='FAIL';$result.final_restore_error=$_.Exception.Message}
 }
 $env:LOCALAPPDATA=$saved
 Write-Evidence $result (Join-Path $root 'summary.json')
 if($result.status -ne 'PASS'){throw 'focused actual v1.3 installer safety QA failed'}
}
