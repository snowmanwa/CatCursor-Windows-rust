# Actual released v1.0.0 helper -> candidate production health handoff.
# No network, no elevating, no external app paths. Run in a normal interactive
# Windows user session with both trusted native binaries already available.
param(
 [Parameter(Mandatory=$true)][ValidateSet('x64','arm64')][string]$Arch,
 [Parameter(Mandatory=$true)][string]$OldExe,
 [Parameter(Mandatory=$true)][string]$NewExe,
 [Parameter(Mandatory=$true)][string]$WorkRoot,
 [string]$CandidateVersion='1.0.1',
 [ValidateSet('success','forced-rollback')][string]$Scenario='success',
 [int]$CacheTimeoutSeconds=120
)
$ErrorActionPreference='Stop'
$principal=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)){throw 'UNTESTED: released helper refuses elevated tokens. Run this test in an unelevated interactive native user session.'}
$actual=[Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
if($actual -ne $(if($Arch -eq 'x64'){'X64'}else{'Arm64'})){throw 'Native architecture required'}
$OldExe=(Resolve-Path -LiteralPath $OldExe).Path;$NewExe=(Resolve-Path -LiteralPath $NewExe).Path
$oldSha=(Get-FileHash -LiteralPath $OldExe -Algorithm SHA256).Hash.ToLowerInvariant()
$expected=if($Arch -eq 'x64'){'58f58cbf2038ca3f6b6b80d912a0538b0b70b2e89b9ee7d6a9b7cdd6df822ebc'}else{'1d5965b8983a9f616ceb7dbceb73b44e7813bb0fc7b525c2ae0ecca3dadcc9e8'}
if($oldSha -ne $expected){throw 'Old EXE must be the actual published v1.0.0 asset, not source-rebuilt test executable'}
if((Get-Item -LiteralPath $OldExe).VersionInfo.ProductVersion -ne '1.0.0' -or (Get-Item -LiteralPath $NewExe).VersionInfo.ProductVersion -ne $CandidateVersion){throw 'Incorrect version'}
$newSha=(Get-FileHash -LiteralPath $NewExe -Algorithm SHA256).Hash.ToLowerInvariant()
$other=$null
if([Threading.Mutex]::TryOpenExisting('Local\CatCursor.Windows',[ref]$other)){$other.Dispose();throw 'Close other ChasePaw instances before this isolated test.'}
$WorkRoot=[IO.Path]::GetFullPath($WorkRoot)
if(Test-Path -LiteralPath $WorkRoot){throw 'WorkRoot must not exist; refuse to overwrite evidence'}
New-Item -ItemType Directory -Path $WorkRoot | Out-Null
$root=(Resolve-Path -LiteralPath $WorkRoot).Path;$target=Join-Path $root 'CatCursorRust.exe'
Copy-Item -LiteralPath $OldExe -Destination $target
# Use only the fixture's private data directory; never migrate real preferences.
$prev=$env:LOCALAPPDATA;$env:LOCALAPPDATA=Join-Path $root 'data';$data=Join-Path $env:LOCALAPPDATA 'CatCursorPure';$prefs=Join-Path $data 'preferences.txt'
New-Item -ItemType Directory -Path (Split-Path $prefs) | Out-Null
$baked=if($Scenario -eq 'success'){1}else{0}
[IO.File]::WriteAllText($prefs,"black`n55`n1`nupdates=0`nupdates_schema=1`nbaked=$baked`nsounds=0`nautoquiet=0`n",[Text.UTF8Encoding]::new($false))
if(-not ('ChasePawLegacyWindows' -as [type])){Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text; using System.Collections.Generic;
public static class ChasePawLegacyWindows {
  private delegate bool EnumProc(IntPtr w, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr w, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr w, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr w, uint msg, IntPtr a, IntPtr b);
  static IntPtr[] Windows(uint pid) {var result=new List<IntPtr>(); EnumWindows((w,l)=>{uint p; GetWindowThreadProcessId(w,out p); var s=new StringBuilder(256); GetClassName(w,s,s.Capacity);if(p==pid&&s.ToString()=="CatCursorRust.Native.v1")result.Add(w);return true;},IntPtr.Zero); return result.ToArray();}
  public static bool Ready(uint pid) {return Windows(pid).Length>0;}
  public static bool Close(uint pid) {var w=Windows(pid); bool sent=false;foreach(var x in w)sent|=PostMessage(x,0x10,IntPtr.Zero,IntPtr.Zero);return sent;}
  public static void CloseExpectedFailure(uint pid) { EnumWindows((w,l)=>{uint p; GetWindowThreadProcessId(w,out p); if(p==pid){var c=new StringBuilder(128);var t=new StringBuilder(256);GetClassName(w,c,c.Capacity);GetWindowText(w,t,t.Capacity);if(c.ToString()=="#32770"&&t.ToString()=="ChasePaw · 更新 / Update")PostMessage(w,0x10,IntPtr.Zero,IntPtr.Zero);}return true;},IntPtr.Zero); }
}
'@
}
function Wait-Until([scriptblock]$Condition,[int]$Seconds,[string]$ErrorText){
 $end=[DateTime]::UtcNow.AddSeconds($Seconds)
 while(-not (&$Condition)){if([DateTime]::UtcNow -ge $end){throw $ErrorText};Start-Sleep -Milliseconds 100}
}
function Find-ActualCache{
 $magic=if($Arch -eq 'arm64'){'CCRA0009'}else{'CCRP0009'}
 foreach($f in @(Get-ChildItem -LiteralPath $data -Directory -Filter 'frame-cache-v9-*'|ForEach-Object{Get-ChildItem -LiteralPath $_.FullName -File -Filter 'cat-0-*.ccrp'})){
  try{$h=New-Object byte[] 88;$stream=[IO.File]::OpenRead($f.FullName);try{$n=$stream.Read($h,0,$h.Length)}finally{$stream.Dispose()}
   $pack=[Text.Encoding]::ASCII.GetString($h,24,64);$count=[BitConverter]::ToUInt32($h,20)
   if($n -eq 88 -and [Text.Encoding]::ASCII.GetString($h,0,8) -eq $magic -and [BitConverter]::ToUInt32($h,8) -eq 0 -and $count -gt 1000 -and $pack -match '^[a-f0-9]{64}
 $parent=Start-Process -FilePath $target -WorkingDirectory $root -PassThru
 Wait-Until {(-not $parent.HasExited) -and [ChasePawLegacyWindows]::Ready($parent.Id)} 20 'Actual old program did not create its normal native UI'
 $cache=$null;$cacheStatus='not_requested_for_rollback'
 if($Scenario -eq 'success'){
  $deadline=[DateTime]::UtcNow.AddSeconds($CacheTimeoutSeconds)
  do {
   if($parent.HasExited){throw 'Actual old program exited while waiting for real baked cache'}
   $cache=Find-ActualCache
   if($cache){break}
   Start-Sleep -Milliseconds 500
  }while([DateTime]::UtcNow -lt $deadline)
  $cacheStatus=if($cache){'actual_old_gui_baked_cache'}else{'UNTESTED_no_committed_old_gui_cache_before_timeout'}
 }
 $prefsSha=(Get-FileHash -LiteralPath $prefs -Algorithm SHA256).Hash.ToLowerInvariant()
 $nonce=[guid]::NewGuid().ToString('N');$stage=Join-Path $root ".catcursor-update-$nonce"
 New-Item -ItemType Directory -Path $stage | Out-Null
 $acl=Get-Acl -LiteralPath $stage;$acl.SetAccessRuleProtection($true,$false)
 $inherit=[Security.AccessControl.InheritanceFlags]'ContainerInherit,ObjectInherit'
 $prop=[Security.AccessControl.PropagationFlags]::None
 $allow=[Security.AccessControl.AccessControlType]::Allow
 foreach($sid in @([Security.Principal.WindowsIdentity]::GetCurrent().User,[Security.Principal.SecurityIdentifier]::new('S-1-5-18'))){$acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new($sid,'FullControl',$inherit,$prop,$allow))}
 Set-Acl -LiteralPath $stage -AclObject $acl
 $helperPath=Join-Path $stage 'helper.exe';Copy-Item -LiteralPath $OldExe -Destination $helperPath
 Copy-Item -LiteralPath $NewExe -Destination (Join-Path $stage 'candidate.exe')
 $plan=[ordered]@{format='CCUPDATE2';name='CatCursorRust.exe';new_sha=$newSha;new_size=(Get-Item -LiteralPath $NewExe).Length;nonce=$nonce;old_sha=$oldSha;old_size=(Get-Item -LiteralPath $OldExe).Length;parent_created=$parent.StartTime.ToFileTimeUtc();parent_pid=$parent.Id;tag=$(if($Scenario -eq 'forced-rollback'){'v99999.1.0'}else{"v$CandidateVersion"})}
 $planPath=Join-Path $stage 'plan.json';[IO.File]::WriteAllText($planPath,($plan|ConvertTo-Json -Compress),[Text.UTF8Encoding]::new($false))
 $digest=(Get-FileHash -LiteralPath $planPath -Algorithm SHA256).Hash.ToLowerInvariant()
 $created=$false;$ready=[Threading.EventWaitHandle]::new($false,[Threading.EventResetMode]::ManualReset,"Local\CatCursorRust.Update.Ready.$nonce",[ref]$created);if(-not $created){throw 'Ready event already exists'}
 $created=$false;$commit=[Threading.EventWaitHandle]::new($false,[Threading.EventResetMode]::ManualReset,"Local\CatCursorRust.Update.Commit.$nonce",[ref]$created);if(-not $created){throw 'Commit event already exists'}
 $helper=Start-Process -FilePath $helperPath -ArgumentList @('--cc-update-apply',$digest) -WorkingDirectory $stage -PassThru
 if(-not $ready.WaitOne(15000)){throw 'Actual v1.0.0 helper did not authenticate the old application'}
 if(-not $commit.Set()){throw 'Could not signal commit'}
 if(-not [ChasePawLegacyWindows]::Close($parent.Id)){throw 'Could not close old process normally'}
 if(-not $parent.WaitForExit(25000) -or $parent.ExitCode -ne 0){throw 'Old application did not shut down normally'}
 # The negative case intentionally lies in the isolated plan tag, without
 # modifying either executable: the candidate rejects the version mismatch.
 # Real old helper must restore exact previous bytes, then show its own error.
 $deadline=[DateTime]::UtcNow.AddSeconds(90)
 $capturedDone=$null
 while(-not $helper.HasExited){
   if($Scenario -eq 'forced-rollback'){
     if(Test-Path -LiteralPath (Join-Path $stage 'done.txt')){$capturedDone=[IO.File]::ReadAllText((Join-Path $stage 'done.txt')).Replace("`r`n","`n")}
     [ChasePawLegacyWindows]::CloseExpectedFailure($helper.Id)
   }
   if([DateTime]::UtcNow -ge $deadline){throw 'Actual released helper did not finish startup/rollback'}
   Start-Sleep -Milliseconds 100
 }
 $wantExit=if($Scenario -eq 'success'){0}else{1}
 if($helper.ExitCode -ne $wantExit){throw "Unexpected actual old helper exit code $($helper.ExitCode), expected $wantExit"}
 $done=if($capturedDone){$capturedDone}else{[IO.File]::ReadAllText((Join-Path $stage 'done.txt')).Replace("`r`n","`n")}
 $expectedDone=if($Scenario -eq 'success'){'success'}else{'rollback'}
 if($done -ne "$expectedDone`n$digest`n"){throw 'Missing exact legacy completion marker'}
 $targetHash=(Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()
 $wantTarget=if($Scenario -eq 'success'){$newSha}else{$oldSha}
 if($targetHash -ne $wantTarget){throw 'Installed/rolled-back target differs from expected bytes'}
 $backupPath=Join-Path $stage 'backup.exe'
 if($Scenario -eq 'success' -and (Get-FileHash -LiteralPath $backupPath -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'Legacy rollback backup differs'}
 if($Scenario -eq 'forced-rollback' -and (Test-Path -LiteralPath $backupPath) -and (Get-FileHash -LiteralPath $backupPath -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'Remaining backup differs'}
 Wait-Until {@(Get-Process -ErrorAction SilentlyContinue|Where-Object{try{$_.Path -eq $target -and [ChasePawLegacyWindows]::Ready($_.Id)}catch{$false}}).Count -eq 1} 20 'Restarted actual target did not create exactly one native UI'
 $running=@(Get-Process -ErrorAction SilentlyContinue|Where-Object{try{$_.Path -eq $target -and [ChasePawLegacyWindows]::Ready($_.Id)}catch{$false}})
 if($running.Count -ne 1 -or -not [ChasePawLegacyWindows]::Close($running[0].Id) -or -not $running[0].WaitForExit(25000)){throw 'Restarted target did not close normally for persisted-data check'}
 if(-not (Test-Path -LiteralPath $prefs) -or (Get-FileHash -LiteralPath $prefs -Algorithm SHA256).Hash.ToLowerInvariant() -ne $prefsSha){throw 'Original-path preferences bytes changed'}
 $cacheUnchanged=$null
 if($cache){
   $cacheUnchanged=(Test-Path -LiteralPath $cache.path) -and (Get-FileHash -LiteralPath $cache.path -Algorithm SHA256).Hash.ToLowerInvariant() -eq $cache.sha256 -and (Get-Item -LiteralPath $cache.path).Length -eq $cache.bytes
   if(-not $cacheUnchanged){throw 'Actual original-path old baked cache changed or disappeared'}
 }
 $result=[ordered]@{scenario=$Scenario;architecture=$Arch;old_release_sha256=$oldSha;new_sha256=$newSha;final_target_sha256=$targetHash;original_path=$target;actual_old_helper=$true;native_health_handoff=($Scenario -eq 'success');actual_old_helper_rollback=($Scenario -eq 'forced-rollback');expected_version_mismatch=($Scenario -eq 'forced-rollback');legacy_marker_exact=$true;backup_exact=$true;preferences_sha256_before=$prefsSha;preferences_unchanged=$true;old_cache_status=$cacheStatus;old_cache=$cache;old_cache_unchanged=$cacheUnchanged;candidate_version=$CandidateVersion;tested_elevated=$false;setup_mode=$false}
 $result|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $root 'actual-legacy-helper.json') -Encoding UTF8
 $result|ConvertTo-Json
}finally{
 if($ready){$ready.Dispose()};if($commit){$commit.Dispose()}
 # Stop only exact fixture executables, not any user applications.
 Get-Process -ErrorAction SilentlyContinue|ForEach-Object{
   try{if($_.Path -eq $target){[ChasePawLegacyWindows]::Close($_.Id)|Out-Null;if(-not $_.WaitForExit(10000)){$_.Kill()}}}catch{}
 }
 if($helper -and -not $helper.HasExited){$helper.Kill();$helper.WaitForExit()}
 $env:LOCALAPPDATA=$prev
}
 -and $f.Directory.Name.StartsWith("frame-cache-v9-$pack") -and $f.Length -gt 88){
    return [pscustomobject]@{path=$f.FullName;name=$f.Name;namespace=$f.Directory.Name;magic=$magic;count=$count;bytes=$f.Length;pack_sha256=$pack;sha256=(Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
   }
  }catch{}
 }
 return $null
}
$parent=$helper=$ready=$commit=$null
try{
 $parent=Start-Process -FilePath $target -WorkingDirectory $root -PassThru
 Wait-Until {(-not $parent.HasExited) -and [ChasePawLegacyWindows]::Ready($parent.Id)} 20 'Actual old program did not create its normal native UI'
 $nonce=[guid]::NewGuid().ToString('N');$stage=Join-Path $root ".catcursor-update-$nonce"
 New-Item -ItemType Directory -Path $stage | Out-Null
 $acl=Get-Acl -LiteralPath $stage;$acl.SetAccessRuleProtection($true,$false)
 $inherit=[Security.AccessControl.InheritanceFlags]'ContainerInherit,ObjectInherit'
 $prop=[Security.AccessControl.PropagationFlags]::None
 $allow=[Security.AccessControl.AccessControlType]::Allow
 foreach($sid in @([Security.Principal.WindowsIdentity]::GetCurrent().User,[Security.Principal.SecurityIdentifier]::new('S-1-5-18'))){$acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new($sid,'FullControl',$inherit,$prop,$allow))}
 Set-Acl -LiteralPath $stage -AclObject $acl
 $helperPath=Join-Path $stage 'helper.exe';Copy-Item -LiteralPath $OldExe -Destination $helperPath
 Copy-Item -LiteralPath $NewExe -Destination (Join-Path $stage 'candidate.exe')
 $plan=[ordered]@{format='CCUPDATE2';name='CatCursorRust.exe';new_sha=$newSha;new_size=(Get-Item -LiteralPath $NewExe).Length;nonce=$nonce;old_sha=$oldSha;old_size=(Get-Item -LiteralPath $OldExe).Length;parent_created=$parent.StartTime.ToFileTimeUtc();parent_pid=$parent.Id;tag="v$CandidateVersion"}
 $planPath=Join-Path $stage 'plan.json';[IO.File]::WriteAllText($planPath,($plan|ConvertTo-Json -Compress),[Text.UTF8Encoding]::new($false))
 $digest=(Get-FileHash -LiteralPath $planPath -Algorithm SHA256).Hash.ToLowerInvariant()
 $created=$false;$ready=[Threading.EventWaitHandle]::new($false,[Threading.EventResetMode]::ManualReset,"Local\CatCursorRust.Update.Ready.$nonce",[ref]$created);if(-not $created){throw 'Ready event already exists'}
 $created=$false;$commit=[Threading.EventWaitHandle]::new($false,[Threading.EventResetMode]::ManualReset,"Local\CatCursorRust.Update.Commit.$nonce",[ref]$created);if(-not $created){throw 'Commit event already exists'}
 $helper=Start-Process -FilePath $helperPath -ArgumentList @('--cc-update-apply',$digest) -WorkingDirectory $stage -PassThru
 if(-not $ready.WaitOne(15000)){throw 'Actual v1.0.0 helper did not authenticate the old application'}
 if(-not $commit.Set()){throw 'Could not signal commit'}
 if(-not [ChasePawLegacyWindows]::Close($parent.Id)){throw 'Could not close old process normally'}
 if(-not $parent.WaitForExit(25000) -or $parent.ExitCode -ne 0){throw 'Old application did not shut down normally'}
 if(-not $helper.WaitForExit(90000) -or $helper.ExitCode -ne 0){throw 'Actual released helper did not successfully verify candidate startup'}
 $done=[IO.File]::ReadAllText((Join-Path $stage 'done.txt')).Replace("`r`n","`n")
 if($done -ne "success`n$digest`n"){throw 'Missing exact legacy completion marker'}
 if((Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant() -ne $newSha){throw 'Installed candidate differs'}
 if((Get-FileHash -LiteralPath (Join-Path $stage 'backup.exe') -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'Legacy rollback backup differs'}
 if(-not (Test-Path -LiteralPath $prefs)){throw 'Fixture preferences missing'}
 $result=[ordered]@{architecture=$Arch;old_release_sha256=$oldSha;new_sha256=$newSha;actual_old_helper=$true;native_health_handoff=$true;legacy_marker_exact=$true;backup_exact=$true;candidate_version=$CandidateVersion;tested_elevated=$false;setup_mode=$false}
 $result|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $root 'actual-legacy-helper.json') -Encoding UTF8
 $result|ConvertTo-Json
}finally{
 if($ready){$ready.Dispose()};if($commit){$commit.Dispose()}
 # Stop only exact fixture executables, not any user applications.
 Get-Process -ErrorAction SilentlyContinue|ForEach-Object{
   try{if($_.Path -eq $target){[ChasePawLegacyWindows]::Close($_.Id)|Out-Null;if(-not $_.WaitForExit(10000)){$_.Kill()}}}catch{}
 }
 if($helper -and -not $helper.HasExited){$helper.Kill();$helper.WaitForExit()}
 $env:LOCALAPPDATA=$prev
}
