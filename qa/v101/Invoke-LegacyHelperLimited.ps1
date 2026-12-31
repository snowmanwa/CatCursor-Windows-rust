# Runs only in the disposable native Windows Actions VM, under its limited
# interactive user token. Never modifies candidate source or machine policy.
param(
 [Parameter(Mandatory=$true)][ValidateSet('x64','arm64')][string]$Arch,
 [Parameter(Mandatory=$true)][string]$OldExe,
 [Parameter(Mandatory=$true)][string]$NewExe,
 [Parameter(Mandatory=$true)][string]$Evidence
)
$ErrorActionPreference='Stop'
$identity=[Security.Principal.WindowsIdentity]::GetCurrent()
$principal=[Security.Principal.WindowsPrincipal]::new($identity)
$session=[Diagnostics.Process]::GetCurrentProcess().SessionId
$token=[ordered]@{
 account=$identity.Name
 session_id=$session
 elevated=$principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
 user_interactive=[Environment]::UserInteractive
 explorer_same_session=@(Get-Process explorer -ErrorAction SilentlyContinue|Where-Object{$_.SessionId -eq $session}).Count
 os_architecture=[Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
}
$status=Join-Path $Evidence 'limited-result.json'
$token|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $Evidence 'limited-token.json') -Encoding UTF8
function Save-Result($result){
 $tmp="$status.tmp"
 $result|ConvertTo-Json -Depth 12|Set-Content -LiteralPath $tmp -Encoding UTF8
 [IO.File]::Move($tmp,$status)
}
if($token.elevated -or -not $token.user_interactive -or $session -eq 0 -or $token.explorer_same_session -eq 0){
 Save-Result ([ordered]@{status='UNTESTED_ENVIRONMENT';reason='No verified unelevated interactive desktop with a same-session Explorer shell; no application launched';token=$token})
 exit 0
}
$success=$rollback=$null
$current='success'
try{
 foreach($scenario in @('success','forced-rollback')){
   $current=$scenario
   $root=Join-Path $Evidence $scenario
   & (Join-Path $PSScriptRoot 'Test-LegacyHelper.ps1') -Arch $Arch -OldExe $OldExe -NewExe $NewExe -WorkRoot $root -CandidateVersion '1.0.1' -Scenario $scenario 2>&1 | Tee-Object -FilePath (Join-Path $Evidence "$scenario.console.log")
   $read=Get-Content -LiteralPath (Join-Path $root 'actual-legacy-helper.json') -Raw|ConvertFrom-Json
   if($scenario -eq 'success'){$success=$read}else{$rollback=$read}
 }
 Save-Result ([ordered]@{status='PASS_ACTUAL_OLD_HELPER';architecture=$Arch;token=$token;success=$success;rollback=$rollback;cache_proven=($success.old_cache_unchanged -eq $true)})
}catch{
 $stageInfo=@()
 $root=Join-Path $Evidence $current
 if(Test-Path -LiteralPath $root){
  foreach($d in @(Get-ChildItem -LiteralPath $root -Directory -Filter '.catcursor-update-*')){
   $stageInfo+= [ordered]@{name=$d.Name;files=@(Get-ChildItem -LiteralPath $d.FullName|Select-Object Name,Length);done=$(if(Test-Path -LiteralPath (Join-Path $d.FullName 'done.txt')){Get-Content -LiteralPath (Join-Path $d.FullName 'done.txt') -Raw}else{$null})}
  }
 }
 $target=Join-Path $root 'CatCursorRust.exe'
 $targetHash=if(Test-Path -LiteralPath $target){(Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()}else{$null}
 $failureKind=if($_.Exception.Message -like '*old program did not create its normal native UI*'){'FAIL_ACTUAL_OLD_APP_STARTUP_OR_FIXTURE'}elseif($_.Exception.Message -like '*old program exited while waiting*'){'FAIL_ACTUAL_OLD_APP_CACHE_EXIT'}else{'FAIL_ACTUAL_HELPER_OR_FIXTURE'}
 Save-Result ([ordered]@{status=$failureKind;architecture=$Arch;scenario=$current;reason=$_.Exception.Message;token=$token;success=$success;rollback=$rollback;stage_info=$stageInfo;final_target_sha256=$targetHash})
 exit 1
}
