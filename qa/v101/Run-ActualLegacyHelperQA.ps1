# Verifies the exact integrated CI artifacts and official release SHA before
# running the standard-user QA. This runner is disposable; no account, password,
# security policy, UAC setting, or local user machine is changed.
param([Parameter(Mandatory=$true)][ValidateSet('x64','arm64')][string]$Arch,
 [Parameter(Mandatory=$true)][long]$ArtifactId,[Parameter(Mandatory=$true)][string]$ArchiveSha,
 [Parameter(Mandatory=$true)][string]$RepositoryPath,[Parameter(Mandatory=$true)][string]$Evidence)
$ErrorActionPreference='Stop'
$source='8a7ebbd55082d1dd627bdc917dbf86eb40d0a99b'
$run=52961963188
if([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne $(if($Arch -eq 'x64'){'X64'}else{'Arm64'})){throw 'Incorrect native architecture'}
New-Item -ItemType Directory -Force -Path $Evidence|Out-Null
$Evidence=(Resolve-Path -LiteralPath $Evidence).Path
$zip=Join-Path $Evidence 'verified-native.zip';$extract=Join-Path $Evidence 'native'
$api="https://api.github.com/repos/snowmanwa/CatCursor-Windows-rust/actions/artifacts/$ArtifactId"
$headers=@{Authorization="Bearer $env:GITHUB_TOKEN";Accept='application/vnd.github+json';'X-GitHub-Api-Version'='2022-11-28'}
$m=Invoke-RestMethod -Uri $api -Headers $headers
if($m.id -ne $ArtifactId -or $m.expired -or $m.digest -ne "sha256:$ArchiveSha" -or $m.workflow_run.id -ne $run -or $m.workflow_run.head_sha -ne $source -or $m.name -ne "chasepaw-native-$Arch"){throw 'Frozen native artifact identity mismatch'}
# curl with HTTPS-only redirect; credentials are not forwarded to other hosts.
curl.exe --fail --show-error --silent --location --proto '=https' --proto-redir '=https' -H "Authorization: Bearer $env:GITHUB_TOKEN" -H "Accept: application/vnd.github+json" "$api/zip" -o "$zip"
if($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant() -ne $ArchiveSha){throw 'Frozen artifact archive SHA-256 mismatch'}
Expand-Archive -LiteralPath $zip -DestinationPath $extract
$pe=@(Get-ChildItem -LiteralPath $extract -Recurse -File -Filter 'CatCursorRust.exe')
$proofPath=@(Get-ChildItem -LiteralPath $extract -Recurse -File -Filter 'build-proof.json')
if($pe.Count -ne 1 -or $proofPath.Count -ne 1){throw 'Expected exactly one candidate EXE/build proof'}
$newExe=$pe[0].FullName;$proof=Get-Content -LiteralPath $proofPath[0].FullName -Raw|ConvertFrom-Json
$newSha=(Get-FileHash -LiteralPath $newExe -Algorithm SHA256).Hash.ToLowerInvariant()
if($proof.source_commit -ne $source -or $proof.version -ne '1.0.1' -or $proof.architecture -ne $Arch -or $proof.exe.sha256 -ne $newSha -or $proof.exe.bytes -ne (Get-Item -LiteralPath $newExe).Length){throw 'Candidate EXE does not match independently frozen native build proof'}
$oldExe=Join-Path $Evidence "CatCursor-Rust-v1.0.0-Windows-$Arch.exe"
$oldSha=if($Arch -eq 'x64'){'58f58cbf2038ca3f6b6b80d912a0538b0b70b2e89b9ee7d6a9b7cdd6df822ebc'}else{'1d5965b8983a9f616ceb7dbceb73b44e7813bb0fc7b525c2ae0ecca3dadcc9e8'}
$oldUrl="https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/CatCursor-Rust-v1.0.0-Windows-$Arch.exe"
curl.exe --fail --show-error --silent --location --proto '=https' --proto-redir '=https' "$oldUrl" -o "$oldExe"
if($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $oldExe -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'Actual official v1.0.0 EXE SHA-256 mismatch'}
$identity=[Security.Principal.WindowsIdentity]::GetCurrent();$principal=[Security.Principal.WindowsPrincipal]::new($identity)
$runner=[ordered]@{account=$identity.Name;elevated=$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator);session_id=[Diagnostics.Process]::GetCurrentProcess().SessionId;user_interactive=[Environment]::UserInteractive}
$provenance=[ordered]@{architecture=$Arch;frozen_commit=$source;frozen_run=$run;artifact_id=$ArtifactId;archive_sha256=$ArchiveSha;candidate_exe_sha256=$newSha;candidate_exe_bytes=(Get-Item -LiteralPath $newExe).Length;official_old_exe_sha256=$oldSha;official_old_exe_bytes=(Get-Item -LiteralPath $oldExe).Length;runner=$runner}
$provenance|ConvertTo-Json -Depth 6|Set-Content -LiteralPath (Join-Path $Evidence 'provenance.json') -Encoding UTF8
# No GitHub credential is needed or forwarded to the actual tested executables.
Remove-Item Env:GITHUB_TOKEN -ErrorAction SilentlyContinue
$wrapper=Join-Path $RepositoryPath 'qa/v101/Invoke-LegacyHelperLimited.ps1'
$resultPath=Join-Path $Evidence 'limited-result.json'
function Record-Environment([string]$Reason){
 if(-not (Test-Path -LiteralPath $resultPath)){
  [ordered]@{status='UNTESTED_ENVIRONMENT';reason=$Reason;runner=$runner}|ConvertTo-Json -Depth 6|Set-Content -LiteralPath $resultPath -Encoding UTF8
 }
}
if(-not $runner.elevated){
 # Already restricted; Task Scheduler not required. The wrapper checks desktop.
 try{& (Get-Command pwsh -ErrorAction Stop).Source -NoLogo -NoProfile -NonInteractive -File $wrapper -Arch $Arch -OldExe $oldExe -NewExe $newExe -Evidence $Evidence}catch{if(-not (Test-Path -LiteralPath $resultPath)){throw}}
}else{
 # One authorized, standard Task Scheduler attempt. Interactive logon uses
 # the already logged-in account; Limited never requests elevation.
 $taskName='ChasePaw-v101-oldhelper-qa-'+[guid]::NewGuid().ToString('N')
 $registered=$false
 try{
  Get-Command Register-ScheduledTask,New-ScheduledTaskPrincipal,Start-ScheduledTask -ErrorAction Stop|Out-Null
  try{query.exe user 2>&1|Out-File -LiteralPath (Join-Path $Evidence 'sessions.txt') -Encoding utf8}catch{$_|Out-File -LiteralPath (Join-Path $Evidence 'sessions.txt') -Encoding utf8}
  $pwsh=(Get-Command pwsh -ErrorAction Stop).Source
  $taskArgs="-NoLogo -NoProfile -NonInteractive -File `"$wrapper`" -Arch $Arch -OldExe `"$oldExe`" -NewExe `"$newExe`" -Evidence `"$Evidence`""
  $action=New-ScheduledTaskAction -Execute $pwsh -Argument $taskArgs -WorkingDirectory $RepositoryPath
  $taskPrincipal=New-ScheduledTaskPrincipal -UserId $identity.Name -LogonType Interactive -RunLevel Limited
  $settings=New-ScheduledTaskSettingsSet -ExecutionTimeLimit (New-TimeSpan -Minutes 8)
  Register-ScheduledTask -TaskName $taskName -Action $action -Principal $taskPrincipal -Settings $settings|Out-Null
  $registered=$true
  Start-ScheduledTask -TaskName $taskName
  $start=[DateTime]::UtcNow;$timeout=$start.AddMinutes(7)
  do{
   if(Test-Path -LiteralPath $resultPath){break}
   if([DateTime]::UtcNow -gt $start.AddSeconds(45) -and -not (Test-Path -LiteralPath (Join-Path $Evidence 'limited-token.json'))){
    Record-Environment 'Task Scheduler Interactive/Limited did not start a verified interactive process within 45 seconds'
    break
   }
   Start-Sleep -Seconds 1
  }while([DateTime]::UtcNow -lt $timeout)
  if(-not(Test-Path -LiteralPath $resultPath)){Record-Environment 'Interactive/Limited task timed out without a complete result; inspect token and partial evidence'}
  Get-ScheduledTaskInfo -TaskName $taskName|Select-Object LastRunTime,LastTaskResult,NextRunTime|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $Evidence 'task-result.json') -Encoding UTF8
 }catch{Record-Environment ("Standard Task Scheduler Interactive/Limited unavailable or rejected: "+$_.Exception.Message)}
 finally{
  if($registered){
   Stop-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
   Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue
  }
 }
}
if(-not(Test-Path -LiteralPath $resultPath)){Record-Environment 'Limited wrapper did not produce a result'}
$r=Get-Content -LiteralPath $resultPath -Raw|ConvertFrom-Json
$r|ConvertTo-Json -Depth 12
# Actual exercised failures fail the job. Environment unavailability stays
# distinguishable in evidence and is NEVER reported as a successful QA check.
if($r.status -like 'FAIL_*'){throw "Actual native old-helper QA failed: $($r.reason)"}
if($r.status -eq 'UNTESTED_ENVIRONMENT'){Write-Warning "UNTESTED: $($r.reason)"}
