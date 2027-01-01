# Actual product recovery path uses Windows KnownFolder LocalAppData, not
# overridden environment. Never decrypt or publish DPAPI content or user's
# paths. Exact raw registry/type/file bytes compared in memory by helper.
function Recovery-Path($profile,$contract){
 $root=[Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)
 if(!$root -or ![IO.Path]::IsPathRooted($root)){throw 'Windows KnownFolder LocalAppData unavailable'}
 if($contract.recovery_relative_path -cne 'CatCursorPure/cursor-theme-recovery-v2.bin'){throw 'unverified pending path contract'}
 $dir=Join-Path $root 'CatCursorPure'
 if(Test-Path -LiteralPath $dir){
  $d=Get-Item -Force -LiteralPath $dir
  if(!$d.PSIsContainer -or ($d.Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'unexpected recovery directory; no QA mutation'}
 }
 return Join-Path $dir 'cursor-theme-recovery-v2.bin'
}
function Test-Pending($profile,$contract){return Test-Path -LiteralPath (Recovery-Path $profile $contract)}
function Read-OpaqueBackup($profile,$contract){
 $file=Recovery-Path $profile $contract
 if(!(Test-Path -LiteralPath $file -PathType Leaf)){throw 'actual pending recovery file absent'}
 $item=Get-Item -Force -LiteralPath $file
 if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -le 8 -or $item.Length -gt 1024*1024){throw 'unexpected backup file type/size'}
 $bytes=[IO.File]::ReadAllBytes($file)
 if([Text.Encoding]::ASCII.GetString($bytes,0,8) -cne 'CPDPB002'){throw 'missing expected DPAPI recovery envelope'}
 return [ordered]@{sha256=([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))).ToLowerInvariant();length=$bytes.Length;magic='CPDPB002';bytes=$bytes}
}
function Public-Backup($raw){return [ordered]@{sha256=$raw.sha256;bytes=$raw.length;magic=$raw.magic;encrypted_dpapi_payload=$true;payload_not_decrypted_or_exported=$true}}
function Verify-PendingBackup($profile,$contract,$registry,[string]$root,[string]$label){
 $r=Read-OpaqueBackup $profile $contract
 $meta=Public-Backup $r
 [void](Assert-Registry $registry)
 $meta.registry_raw_and_files_unchanged=$true
 $meta.scope='observed actual durable protected record during active theme; native transaction/source validates pre-mutation write ordering'
 Write-Evidence $meta (Join-Path $root ($label+'.json'))
 return $meta
}
function Capture-Pending($profile,$contract,[string]$root,[string]$label){
 $r=Read-OpaqueBackup $profile $contract;Write-Evidence (Public-Backup $r) (Join-Path $root ($label+'.json'));return $r
}
function Replay-PendingForFixture($profile,$contract,$captured){
 if(Test-Pending $profile $contract){throw 'will not overwrite any recovery record'}
 $file=Recovery-Path $profile $contract
 if(!$captured.bytes -or $captured.magic -ne 'CPDPB002'){throw 'actual captured encrypted record required'}
 $f=[IO.FileStream]::new($file,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$f.Write($captured.bytes,0,$captured.bytes.Length);$f.Flush($true)}finally{$f.Dispose()}
 $r=Read-OpaqueBackup $profile $contract
 if($r.sha256 -ne $captured.sha256){throw 'replayed exact opaque recovery record mismatch'}
}
function Block-PendingPath($profile,$contract){
 if(Test-Pending $profile $contract){throw 'cannot place a fixture over an existing recovery record'}
 $file=Recovery-Path $profile $contract;$dir=Split-Path $file
 if(!(Test-Path -LiteralPath $dir)){New-Item -ItemType Directory $dir|Out-Null}
 New-Item -ItemType Directory $file|Out-Null
}
function Unblock-PendingFixture($profile,$contract){
 $file=Recovery-Path $profile $contract
 if(!(Test-Path -LiteralPath $file -PathType Container)){throw 'blocked fixture directory missing/replaced'}
 if(@(Get-ChildItem -Force -LiteralPath $file).Count -ne 0){throw 'refuse recursive deletion of blocked fixture'}
 Remove-Item -LiteralPath $file
}
function Get-FixtureCursor([string]$ArtDir,[int]$Role,[int]$Size){
 $pattern=('role-{0:D2}-*-{1}px.cur' -f $Role,$Size)
 $found=@(Get-ChildItem -File -LiteralPath $ArtDir -Filter $pattern)
 if($found.Count -ne 1){throw "exact actual native CUR artifact not found $pattern"}
 return $found[0].FullName
}
function Hash-Bytes([byte[]]$b){return ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($b))).ToLowerInvariant()}
function Redact-Registry($reg){
 $rows=@()
 foreach($v in $reg.raw){
  $rows+=[ordered]@{subkey=$v.Subkey;value_name=$v.Name;present=$v.Present;registry_type=$v.Type;raw_bytes_sha256=if($v.Present){Hash-Bytes ([Convert]::FromBase64String($v.Base64))}else{$null};expanded_path_sha256=if($v.ExpandedPath){Hash-Bytes ([Text.Encoding]::Unicode.GetBytes($v.ExpandedPath))}else{$null};file_bytes=$v.FileBytes;file_sha256=$v.FileSha256;path_status=$v.PathStatus}
 }
 return [ordered]@{full_exact_snapshot_sha256=$reg.sha256;redacted_raw_values=$true;values=$rows;comparison_scope='exact raw type/existence/bytes, current cursor paths and file hashes'}
}

function Wait-InstallDecisionModal($p,[string]$exe,$contract,[string]$kind,[bool]$allowConfirm=$true){
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{
  if($p.HasExited){throw 'actual installed candidate exited before decision modal'}
  $x=@([V120ThemeControl]::Modals($p,$exe))
  if($x.Count -gt 1){throw 'unexpected multiple installer theme decision dialogs'}
  if($x.Count -eq 1){
   $m=$x[0];$rules=if($allowConfirm){@('confirm',$kind)}else{@($kind)}
   foreach($k in $rules){$rule=$contract.dialogs.$k;if($m.Title -ceq $rule.title -and $m.Body -match $rule.body_regex){return @{kind=$k;modal=$m}}}
   throw "unexpected actual install-theme dialog: $($m.Title): $($m.Body)"
  }
  Start-Sleep -Milliseconds 125
 }while($clk.Elapsed.TotalSeconds -lt 10)
 throw 'expected actual installed theme decision dialog absent'
}
function Assert-InstallRejectionDialog($row,$contract,[string]$kind){
 if($row.kind -ne $kind -or !$row.modal.HasOk -or $row.modal.HasCancel -or $row.modal.HasYes -or $row.modal.HasNo){throw "actual install-theme rejection did not show expected error $kind"}
}
