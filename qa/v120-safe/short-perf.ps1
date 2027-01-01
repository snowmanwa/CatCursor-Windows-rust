[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][Alias('Contract')][string]$ContractPath,[Parameter(Mandatory)][string]$OutDir)
. (Join-Path $PSScriptRoot 'common.ps1')
. (Join-Path $PSScriptRoot 'recovery-proof.ps1')
if((Confirm-Arch) -ne 'x64'){throw 'matched normal performance on native x64 only'}
$exe=(Resolve-Path -LiteralPath $Exe).Path;$proof=Assert-ExactBuild $exe $BuildProof;$contract=Get-Content -Raw -LiteralPath $ContractPath|ConvertFrom-Json
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'fresh performance evidence directory'}
New-Item -ItemType Directory $root|Out-Null
Add-Type -Path (Join-Path $PSScriptRoot 'motion-probe.cs')
$old=Get-OldReleaseFile (Join-Path $root 'old-release') 'exe' 'x64'
$saved=$env:LOCALAPPDATA;$p=$null;$path=$null;$profile=$null;$initial=Snap-Roles;Check-AllRolesObservable $initial;$reg=Registry-Snapshot
$orders=@(@('old','off','theme'),@('theme','off','old'))
Write-Evidence ([ordered]@{source=$proof.source_commit;candidate_sha=$proof.exe.sha256;old_sha=$old.sha256;old_release='v1.1.0';normal_orders=$orders;warm_seconds=12;activity_seconds=12;idle_settle_seconds=12;idle_measured_seconds=12;seed='one real official old black/78 cold cache, same ccrp+ccri byte-for-byte reused';baked_orders=@(@('old','off','theme'));no_outlier_exclusion=$true;report_position_proxy_not_physical_fps=$true;physical_windows_tested=$false}) (Join-Path $root 'plan.json')
Get-CimInstance Win32_Processor|Select Name,NumberOfCores,NumberOfLogicalProcessors|ConvertTo-Json|Set-Content (Join-Path $root 'cpu.json')
Get-CimInstance Win32_OperatingSystem|Select Caption,BuildNumber|ConvertTo-Json|Set-Content (Join-Path $root 'os.json')
function Idle-Samples($p,[string]$path,[int]$gid,[string]$csv){
 Start-Sleep -Seconds 12
 $rows=[Collections.Generic.List[object]]::new();$g=$null
 if($gid){$g=Get-Process -Id $gid;[V120ThemeControl]::Verify($g,$path)}
 $clk=[Diagnostics.Stopwatch]::StartNew()
 for($i=0;$i -le 12;$i++){
  $remain=([double]$i-$clk.Elapsed.TotalSeconds)*1000
  if($remain -gt 0){Start-Sleep -Milliseconds ([int][Math]::Ceiling($remain))}
  [V120ThemeControl]::Verify($p,$path);$p.Refresh();$gm=0;$gcpu=0;$r=Own-Resources $p $path
  if($g){[V120ThemeControl]::Verify($g,$path);$g.Refresh();$gm=$g.PrivateMemorySize64;$gcpu=$g.TotalProcessorTime.TotalSeconds}
  $rows.Add([pscustomobject]@{elapsed_s=$clk.Elapsed.TotalSeconds;main_cpu_s=$p.TotalProcessorTime.TotalSeconds;guard_cpu_s=$gcpu;main_private_bytes=$p.PrivateMemorySize64;guard_private_bytes=$gm;main_gdi=$r.main_gdi;guard_gdi=$r.guard_gdi;main_user=$r.main_user;guard_user=$r.guard_user})
 }
 $rows|Export-Csv -NoTypeInformation -LiteralPath $csv
 if($rows.Count -ne 13 -or $rows[-1].elapsed_s-$rows[0].elapsed_s -lt 11.5){throw 'actual idle measurement incomplete'}
}
function Cache-Inventory($profile){
 $base=Join-Path $profile.data 'CatCursorPure'
 $files=@(Get-ChildItem -Recurse -File -LiteralPath $base|Where-Object{$_.Name -like '*.ccrp' -or $_.Name -like '*.ccri'})
 if($files.Count -ne 2){return @()}
 $pack=@($files|Where-Object{$_.Name -like 'cat-0-*.ccrp'});$idx=@($files|Where-Object{$_.Name -like 'cat-0-*.ccri'})
 if($pack.Count -ne 1 -or $idx.Count -ne 1 -or $pack[0].BaseName -ne $idx[0].BaseName -or $pack[0].DirectoryName -ne $idx[0].DirectoryName){return @()}
 $rows=@()
 foreach($f in @($pack[0],$idx[0])){
  $rows+=[ordered]@{relative=[IO.Path]::GetRelativePath($profile.data,$f.FullName);bytes=$f.Length;sha256=(Get-FileHash -Algorithm SHA256 -LiteralPath $f.FullName).Hash.ToLowerInvariant();last_write_utc_ticks=$f.LastWriteTimeUtc.Ticks}
 }
 return $rows
}
function Cache-Equal($a,$b,[bool]$timestamps=$false){
 if($a.Count -ne 2 -or $b.Count -ne 2){return $false}
 for($i=0;$i -lt $a.Count;$i++){
  if($a[$i].relative -ne $b[$i].relative -or $a[$i].sha256 -ne $b[$i].sha256 -or $a[$i].bytes -ne $b[$i].bytes -or ($timestamps -and $a[$i].last_write_utc_ticks -ne $b[$i].last_write_utc_ticks)){return $false}
 }
 return $true
}
function Seed-One {
 $script:profile=New-Profile $root 'official-old-cold-seed' 1 $true;$script:path=$old.file
 $script:p=Start-Owned $path $profile
 if(!(Wait-Control $p $path)){throw 'actual old baked seed control missing'}
 $clock=[Diagnostics.Stopwatch]::StartNew();$inv=@()
 do{
  if($p.HasExited){throw 'old official seed app exited'}
  $inv=@(Cache-Inventory $profile);if($inv.Count -eq 2){break}
  Start-Sleep -Milliseconds 400
 }while($clock.Elapsed.TotalSeconds -lt 180)
 if($inv.Count -ne 2){throw 'one actual black78 seed did not complete in 180s; do not substitute fabricated cache'}
 if(![V120ThemeControl]::Close($p,$path)){throw 'official seed app close failed'};$script:p=$null
 $after=@(Cache-Inventory $profile);if(!(Cache-Equal $inv $after)){throw 'official seed files unstable at exit'}
 $script:seedProfile=$profile;$script:seedCache=$after
 Write-Evidence ([ordered]@{one_cold_seed=$true;coat='black';size=78;elapsed_s=$clock.Elapsed.TotalSeconds;files=$after;actual_old_exe_sha=$old.sha256}) (Join-Path $root 'one-seed.json')
}
function Copy-Seed($profile){
 foreach($f in $seedCache){
  $src=Join-Path $seedProfile.data $f.relative;$dest=Join-Path $profile.data $f.relative
  New-Item -ItemType Directory -Force (Split-Path $dest)|Out-Null
  if(Test-Path -LiteralPath $dest){throw 'fresh warm profile required'}
  Copy-Item -LiteralPath $src -Destination $dest
 }
 $rows=@(Cache-Inventory $profile)
 if(!(Cache-Equal $seedCache $rows)){throw 'warm seed not exact byte copy'}
 return $rows
}
function Warm-ReadyProof([string]$who,[string]$path){
 # This is the exact application's native benchmark state=2 using an
 # exact transplanted cache, not a second cold bake. Verify no writes.
 $dir=Join-Path $root ('warm-ready-'+$who);New-Item -ItemType Directory $dir|Out-Null
 $prof=New-Profile $dir 'appdata' 1 $true
 $before=@(Copy-Seed $prof);$env:LOCALAPPDATA=$prof.data
 $proc=Start-Process -FilePath $path -ArgumentList '--benchmark-baked' -WorkingDirectory $dir -PassThru
 if(!$proc.WaitForExit(30000) -or $proc.ExitCode -ne 0){throw 'actual warm-ready benchmark failed'}
 $t=Get-Content -Raw -LiteralPath (Join-Path $dir 'benchmark.txt')
 if($t -notmatch '(?m)^baked_state 2\b' -or !(Cache-Equal $before @(Cache-Inventory $prof) $true)){throw 'warm test was not actual ready or rewrote cache'}
 Write-Evidence ([ordered]@{state=2;cache_exact_unchanged=$true;binary_sha=if($who -eq 'old'){$old.sha256}else{$proof.exe.sha256};profile_cache=$before}) (Join-Path $dir 'ready-proof.json')
}
function Trial([string]$scope,[int]$pair,[string[]]$order,[string]$who,[bool]$baked){
 if(Test-Pending $profile $contract){throw 'prior candidate recovery record remains'}
 No-OtherPets;if(!(Scheme-Same $initial (Snap-Roles))){throw 'original scheme changed before actual comparison'}
 [void](Assert-Registry $reg)
 $script:path=if($who -eq 'old'){$old.file}else{$exe}
 $dir=Join-Path $root "$scope/pair-$pair/$who";New-Item -ItemType Directory -Force $dir|Out-Null
 $script:profile=New-Profile $dir 'appdata' 1 $baked
 $before=@();if($baked){$before=@(Copy-Seed $profile)}
 $script:p=Start-Owned $path $profile
 if(!(Wait-Control $p $path)){throw 'actual normal window missing'}
 # All three variants open and close their real Settings once, keeping
 # preview/window initialization symmetric. ON activates via real button
 # and confirmation; OFF and old remain System.
 $ui=Invoke-MenuSettings $p $path ($who -eq 'old')
 if($who -eq 'theme'){
  Click-ThemeControl $p $path $ui
  $m=Wait-Modal $p $path $contract 'confirm'
  if($m.DefaultButton -ne 2 -or !$m.HasCancel){throw 'actual theme performance confirmation not default Cancel'}
  [V120ThemeControl]::Answer($p,$path,$m,1)
  $r=Wait-State $p $path $profile $initial $reg 'actual-performance-theme' 'theme' $true 1
  if(!$r.matched -or $r.changed_roles.Count -ne 17){throw 'actual performance run did not install all 17 roles'}
 }else{
  if(!(Scheme-Same $initial (Snap-Roles))){throw 'OFF comparator unexpectedly changed system pointers'}
 }
 $closeId=if($who -eq 'old'){if($ui -eq 'modern'){2120}else{1005}}elseif($ui -eq 'modern'){2167}else{1024}
 if(![V120ThemeControl]::CloseSettings($p,$path,$closeId)){throw 'actual settings close for fair performance failed'}
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{$settings=@([V120ThemeControl]::ControlEvidence($p,$path,$closeId));if($settings.Count -eq 0){break};Start-Sleep -Milliseconds 100}while($clk.Elapsed.TotalSeconds -lt 5)
 if($settings.Count -ne 0){throw 'settings still open in performance trial'}
 $guard=@(Children-Guard $p $path);$gid=if($who -eq 'theme'){if($guard.Count -ne 1){throw 'actual active theme guard missing'};[int]$guard[0]}else{if($guard.Count -ne 0){throw 'unexpected OFF guard'};0}
 $m=[V120SafeMotionProbe]::Measure($p,$path,12,12,(Join-Path $dir 'samples.csv'),$gid)
 if(!$m.CursorRestored){throw 'actual cursor driver failed to restore its original position'}
 Idle-Samples $p $path $gid (Join-Path $dir 'idle.csv')
 $exit=Finish-Exit $p $path $initial $reg $false;$script:p=$null
 if(Test-Pending $profile $contract){throw 'actual finished trial left pending recovery'}
 $cacheExact=$null
 if($baked){$after=@(Cache-Inventory $profile);$cacheExact=Cache-Equal $before $after $true;if(!$cacheExact){throw 'normal baked performance trial rewrote proven seed/cache'};Write-Evidence ([ordered]@{before=$before;after=$after;cache_exact_same=$true;no_cold_rebake=$true}) (Join-Path $dir 'cache.json')}
 $m.OwnedProcessClosed=$true;$motion=[ordered]@{};foreach($f in $m.GetType().GetFields()){$motion[$f.Name]=$f.GetValue($m)}
 Write-Evidence ([ordered]@{scope=$scope;variant=$who;pair=$pair;order=$order;binary_sha=if($who -eq 'old'){$old.sha256}else{$proof.exe.sha256};motion=$motion;scheme_restored=$exit.actual_role_signatures_restored;requested_mode=1;theme_enabled=$who -eq 'theme';actual_17_active=$who -eq 'theme';cache_exact_same=$cacheExact}) (Join-Path $dir 'result.json')
 $env:LOCALAPPDATA=$saved
}
try{
 if(Test-Pending $profile $contract){throw 'preexisting durable recovery record; no comparison'}
 for($i=1;$i -le 2;$i++){foreach($who in $orders[$i-1]){Trial 'normal' $i $orders[$i-1] $who $false}}
 Seed-One
 Warm-ReadyProof 'old' $old.file
 Warm-ReadyProof 'candidate' $exe
 foreach($who in @('old','off','theme')){Trial 'baked' 1 @('old','off','theme') $who $true}
 # One same-machine default System benchmark for each exact binary. It
 # deliberately cannot prove enabled-Theme FPS.
 foreach($who in @('old','off')){
  $q=if($who -eq 'old'){$old.file}else{$exe};$dir=Join-Path $root "benchmark/$who";New-Item -ItemType Directory $dir|Out-Null
  $prof=New-Profile $dir 'appdata';$env:LOCALAPPDATA=$prof.data
  $pr=Start-Process -FilePath $q -ArgumentList '--benchmark' -WorkingDirectory $dir -PassThru
  if(!$pr.WaitForExit(30000) -or $pr.ExitCode -ne 0 -or !(Test-Path -LiteralPath (Join-Path $dir 'benchmark.txt'))){throw 'default System benchmark failed'}
 }
 python (Join-Path $PSScriptRoot 'analyze-short-perf.py') --root $root
 if($LASTEXITCODE -ne 0){throw 'short matched evidence incomplete'}
}catch{
 if($_.Exception.Message -like 'UNTESTED_HOSTED_MENU*'){
  Write-Evidence ([ordered]@{source=$proof.source_commit;status='UNTESTED_HOSTED_MENU';reason=$_.Exception.Message;actual_matched_performance_complete=$false;physical_windows_tested=$false;no_fabricated_measurements=$true}) (Join-Path $root 'summary.json')
  Write-Host 'No complete matched performance claim: actual owned foreground Settings UI not accessible'
 }else{throw}
}finally{
 if($p -and !$p.HasExited -and $path){try{[void][V120ThemeControl]::Close($p,$path)}catch{};if(!$p.HasExited){try{[V120ThemeControl]::Verify($p,$path);$p.Kill();[void]$p.WaitForExit(10000)}catch{}}}
 $emergency=$false
 if(!(Scheme-Same $initial (Snap-Roles))){$emergency=$true;[void][V120ThemeControl]::ReloadScheme();Start-Sleep -Milliseconds 200}
 $exact=Scheme-Same $initial (Snap-Roles);$regExact=(Registry-Snapshot).sha256 -eq $reg.sha256
 Write-Evidence ([ordered]@{emergency_cleanup=$emergency;exact_original_roles=$exact;exact_original_registry_and_files=$regExact;pending_recovery_present=(Test-Pending $profile $contract)}) (Join-Path $root 'cleanup.json')
 $env:LOCALAPPDATA=$saved
 if($emergency -or !$exact -or !$regExact -or (Test-Pending $profile $contract)){throw 'matched performance cleanup did not independently restore scheme'}
}
