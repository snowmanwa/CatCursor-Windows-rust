[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$OutDir)
Add-Type -Path @((Join-Path $PSScriptRoot 'native-control.cs'),(Join-Path $PSScriptRoot 'settings-live.cs'))
. (Join-Path $PSScriptRoot 'common.ps1')
. (Join-Path $PSScriptRoot 'recovery-proof.ps1')
$exe=(Resolve-Path -LiteralPath $Exe).Path;$proof=Assert-ExactBuild $exe $BuildProof;$arch=Confirm-Arch
$contract=Get-Content -Raw (Join-Path $PSScriptRoot 'contract.json')|ConvertFrom-Json
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path $root){throw 'fresh output directory required'}
New-Item -ItemType Directory -Path $root|Out-Null
New-Item -ItemType Directory -Path (Join-Path $root 'screens')|Out-Null
$records=[Collections.Generic.List[object]]::new()
$result=[ordered]@{source=$proof.source_commit;exe_sha256=$proof.exe.sha256;architecture=$arch;status='RUNNING';physical_windows_tested=$false;actual_user_entry='UNTESTED';live_modes='UNTESTED';preview_isolation='UNTESTED';theme_cancel_restore_guard='UNTESTED';scroll_pixels='UNTESTED';resource_close='UNTESTED';screenshots='native visible screen if exact ownership; otherwise native PrintWindow and no compositor claim';synthetic_dpi='see native SettingsWindow test';compositor_physical_mixed_dpi='UNTESTED';records=$records;emergency_cleanup_used=$false}
$save=$env:LOCALAPPDATA;$p=$null;$initial=$null;$reg=$null;$profile=$null
function Row($r){$records.Add($r);Write-Host ('V130_ACTUAL '+($r|ConvertTo-Json -Depth 12 -Compress))}
function Fields{
 $ls=@(Get-Content -LiteralPath $profile.prefs);if($ls.Count -lt 3){throw 'incomplete actual saved settings'}
 $m=[ordered]@{coat=$ls[0];size=$ls[1];shapes=$ls[2];sha256=(Get-FileHash -LiteralPath $profile.prefs -Algorithm SHA256).Hash.ToLowerInvariant()}
 for($i=3;$i -lt $ls.Count;$i++){if($ls[$i] -match '^([^=]+)=(.*)$'){$m[$Matches[1]]=$Matches[2]}}
 return $m
}
function Wait-Fields($want){
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{
   if($p.HasExited){throw 'actual candidate exited while waiting for settings save'}
   $f=Fields;$good=$true
   foreach($k in $want.Keys){if(!($f.Contains($k)) -or "$($f[$k])" -cne "$($want[$k])"){$good=$false;break}}
   if($good){return $f}
   Start-Sleep -Milliseconds 125
 }while($clk.Elapsed.TotalSeconds -lt 10)
 throw ('actual live/Apply persistence failed: expected '+($want|ConvertTo-Json -Compress)+' actual '+($f|ConvertTo-Json -Compress))
}
function Current-Ui {
 if(!(Wait-Control $p $exe)){return 'NO_CONTROL'}
 try{$ui=Invoke-MenuSettings $p $exe}catch{if($_.Exception.Message -like 'UNTESTED_HOSTED_MENU*'){return 'UNTESTED_HOSTED_MENU'};throw}
 if($ui -ne 'modern'){return 'LEGACY_FALLBACK'}
 if([V130LiveSettings]::Root($p,$exe) -eq [IntPtr]::Zero){throw 'actual modern settings window not observed'}
 return 'modern'
}
function Click-Visible([int]$id){
 $r=[V130LiveSettings]::Click($p,$exe,$id)
 if(!$r.Visible -or !$r.Enabled -or !$r.FullyExposed){throw "not a fully exposed actual native button $id"}
 Start-Sleep -Milliseconds 125
 return $r
}
function Page([int]$page){
 [void](Click-Visible (2190+$page))
 $ids=[int[]]@(2190,2191,2192,2193,2100,2131,2150,2121,2167,2168,2200,2222,2180,2140,2162,2164,2165,2161,2163,2166,2172)
 $c=@([V130LiveSettings]::Controls($p,$exe,$ids))
 foreach($i in 0..3){
   $tab=@($c|Where-Object Id -eq (2190+$i))[0]
   if(!$tab.Visible -or (($tab.Name -match ': Selected$') -ne ($i -eq $page))){throw "real tab selection/visibility mismatch $($tab.Name)"}
 }
 $pageIds=@{0=@(2100,2131,2150);1=@(2121,2167,2168,2200,2222);2=@(2180);3=@(2140,2162,2164,2165)}
 for($i=0;$i -lt 4;$i++){foreach($id in $pageIds[$i]){
   $actual=@($c|Where-Object Id -eq $id)
   if($actual.Count -ne 1 -or $actual[0].Visible -ne ($i -eq $page)){throw "page visibility mismatch: selected=$page id=$id actual=$($actual[0].Visible)"}
 }}
 foreach($id in @(2161,2163,2166,2172)){if(!(@($c|Where-Object Id -eq $id)[0].Visible)){throw "persistent footer hidden $id"}}
 $focus=[V130LiveSettings]::FocusId($p,$exe)
 Row ([ordered]@{stage='real-visible-tab';tab=$page;native_dpi=[V130LiveSettings]::Dpi($p,$exe);focus_id=$focus;controls=$c;scroll=[V130LiveSettings]::Scroll($p,$exe)})
}
function Assert-Selected([int]$id){
 $q=[V130LiveSettings]::Control($p,$exe,$id)
 if(!$q.Visible -or $q.Name -notmatch ': Selected$'){throw "actual local preview selection $id missing: $($q.Name)"}
 return $q
}
function Capture([string]$name,[bool]$panel=$false,[bool]$fallback=$true){
 Start-Sleep -Milliseconds 200
 $path=Join-Path $root ('screens/'+$name+'.bmp')
 $r=[V130LiveSettings]::Capture($p,$exe,$panel,$path,$fallback)
 Row ([ordered]@{stage='native-capture';name=$name;capture=$r;panel_only=$panel})
 return $r
}
function Reset-Scroll{[V130LiveSettings]::ScrollCommand($p,$exe,6);Start-Sleep -Milliseconds 125}
function Close-SettingsActual{
 [V130LiveSettings]::Close($p,$exe)
 $clk=[Diagnostics.Stopwatch]::StartNew()
 do{if([V130LiveSettings]::Root($p,$exe) -eq [IntPtr]::Zero){break};Start-Sleep -Milliseconds 100}while($clk.Elapsed.TotalSeconds -lt 10)
 if([V130LiveSettings]::Root($p,$exe) -ne [IntPtr]::Zero){throw 'actual window did not close'}
 # Allow delayed App owner disposal of the closed HWND's preview objects.
 Start-Sleep -Milliseconds 1400
 return Own-Resources $p $exe
}
function Assert-NoChange([string]$hash){
 if((Fields).sha256 -ne $hash -or !(Scheme-Same $initial (Snap-Roles))){throw 'pure local preview/performance/hidden page changed global cursor or preferences'}
 [void](Assert-Registry $reg)
}
function Preview-And-Live {
 Page 0
 Reset-Scroll
 [void](Capture '01-appearance')
 [void](Click-Visible 2101)
 [void](Wait-Fields @{coat='orange';size='78';opacity='100'})
 [void](Click-Visible 2130)
 [void](Wait-Fields @{coat='orange';size='55'})
 [V130LiveSettings]::Slider($p,$exe,64)
 [void](Wait-Fields @{coat='orange';size='55';opacity='64'})
 [void](Assert-Selected 2101);[void](Assert-Selected 2130)
 [void](Capture '02-appearance-live-orange-55-64')
 $result.live_modes='actual pet selection, size, slider value persisted without Apply'
 $before=(Fields).sha256
 Page 1
 Reset-Scroll
 [void](Click-Visible 2202);[void](Click-Visible 2222)
 [void](Assert-Selected 2202);[void](Assert-Selected 2222)
 [void](Capture '03-pointer-busy-64')
 # The local-only 17-role previews must not alter the entire Windows scheme,
 # theme bit, old pointer mode, or any preferences file; not even temporarily.
 Assert-NoChange $before
 Page 2
 [void](Capture '04-interaction')
 Page 3
 [void](Capture '05-performance-readonly')
 Assert-NoChange $before
 Page 1
 [void](Assert-Selected 2202);[void](Assert-Selected 2222)
 [void](Click-Visible 2206);[void](Click-Visible 2220);[void](Assert-Selected 2206);[void](Assert-Selected 2220)
 [void](Capture '06-pointer-text-32')
 Assert-NoChange $before
 $result.preview_isolation='real selected native role/size persisted across tabs only; system/prefs SHA unchanged'
 # Actual SystemDot and System are instant LIVE, while interaction prefs still
 # stage until Apply. Never send a fake application owner setting directly.
 [void](Click-Visible 2122)
 [void](Wait-Fields @{pointer='2';chasepaw_cursor_theme='0'})
 if(!(Scheme-Same $initial (Snap-Roles))){throw 'SystemDot altered native system roles'}
 [void](Click-Visible 2121)
 [void](Wait-Fields @{pointer='1';coat='orange';size='55';opacity='64'})
 Page 2
 $pre=Fields;$old=$pre.enhanced_interaction
 [void](Click-Visible 2166)
 Start-Sleep -Milliseconds 350
 if((Fields).sha256 -ne $pre.sha256){throw 'interaction preference persisted without Apply'}
 Page 3
 [void](Click-Visible 2172)
 $want=if($old -eq '1'){'0'}else{'1'}
 $after=Wait-Fields @{enhanced_interaction=$want;coat='orange';size='55';opacity='64';pointer='1';chasepaw_cursor_theme='0'}
 Row ([ordered]@{stage='actual-live-vs-staged-Apply';before=$pre;after=$after;preview_only_no_write=$true;system_roles_unchanged=Scheme-Same $initial (Snap-Roles)})
 $result.live_modes='PASS actual pet/size/opacity/pointer LIVE, interaction staged then Apply without overriding live'
}
function Scroll-Audit{
 # No system DPI/theme alteration. The independent native HWND test exercises
 # synthetic five DPI and both supported palettes; this is actual current
 # hosted desktop. Actual owner resize and scrollbar messages, no global input.
 Page 1;[void](Click-Visible 2200)
 # Pause the real pet by its actual Settings button to exclude the moving desktop
 # pet overlay from foreground panel pixel comparisons. Restore later.
 [void](Click-Visible 2174);Start-Sleep -Milliseconds 350
 if(([V130LiveSettings]::Control($p,$exe,2174)).Name -ne 'Resume'){throw 'actual pause did not acknowledge'}
 [V130LiveSettings]::Resize($p,$exe,600,470);Start-Sleep -Milliseconds 250
 $allScreen=$true
 foreach($page in 0..3){
   Page $page;Reset-Scroll;$a=[V130LiveSettings]::Scroll($p,$exe)
   [V130LiveSettings]::ScrollCommand($p,$exe,7);Start-Sleep -Milliseconds 160
   $b=[V130LiveSettings]::Scroll($p,$exe)
   [V130LiveSettings]::ScrollCommand($p,$exe,6)
   [V130LiveSettings]::ScrollCommand($p,$exe,7)
   $b2=[V130LiveSettings]::Scroll($p,$exe)
   [V130LiveSettings]::ScrollCommand($p,$exe,6);Start-Sleep -Milliseconds 180
   $c=[V130LiveSettings]::Scroll($p,$exe)
   if($a[3] -ne 0 -or $b[3] -ne $b2[3] -or $c[3] -ne 0 -or ($b[1]-[int]$b[2]+1 -gt 0 -and $b[3] -le 0)){throw "actual page scroll range/top/bottom mismatch page=$page"}
   # Verify per-page scroll retention via real native tab selections. Pointer
   # and Appearance are static previews for exact audit; performance updates
   # intentional dynamic metrics, so compare its geometry and screenshot only.
   [V130LiveSettings]::ScrollCommand($p,$exe,7)
   $held=[V130LiveSettings]::Scroll($p,$exe)
   Page (($page+1)%4);Page $page
   $restored=[V130LiveSettings]::Scroll($p,$exe)
   if($held[3] -ne $restored[3]){throw "actual page scroll position not retained page=$page"}
   Reset-Scroll
   if($page -eq 3){
      [void](Capture "07-compact-performance" $true $true)
      Row @{stage='scroll-metrics-page';tab=$page;initial=$a;bottom=$b;top_again=$c;retained=$held[3];pixel_comparison='UNTESTED deliberate dynamic metrics'}
      continue
   }
   $live=Capture "scroll-$page-live" $true $false
   [V130LiveSettings]::CleanPaint($p,$exe)
   $clean=Capture "scroll-$page-clean" $true $false
   if(!$live.Captured -or !$clean.Captured){$allScreen=$false;Row @{stage='scroll-screen-occlusion';tab=$page;live=$live.Mode;clean=$clean.Mode};continue}
   if($live.Width -ne $clean.Width -or $live.Height -ne $clean.Height -or $live.Sha256 -ne $clean.Sha256){throw "actual compositor live-vs-clean scroll pixels differ page=$page; raw captures retained"}
   Row @{stage='actual-scroll-live-clean-exact';tab=$page;dims=@($live.Width,$live.Height);sha256=$live.Sha256;pixel_diffs=0}
 }
 $result.scroll_pixels=if($allScreen){'PASS real foreground native current-DPI static 3 pages live=clean; dynamic metrics page geometry only'}else{'PARTIAL actual scroll geometry/pass; screen occlusion prevents some pixels; native test separately covers dark/light and synthetic DPI'}
 [V130LiveSettings]::Resize($p,$exe,1020,780);Start-Sleep -Milliseconds 250
 [void](Click-Visible 2174);Start-Sleep -Milliseconds 350
 if(([V130LiveSettings]::Control($p,$exe,2174)).Name -ne 'Pause'){throw 'actual resume did not acknowledge'}
}
function Resource-Cycles {
 # One real warmed close baseline and two actual reopen/close rounds.
 # Compare exact GDI/USER counts after repeated close; memory and thread
 # observations retained, not presented as a long-run leak benchmark.
 $first=Close-SettingsActual;Row @{stage='resource-warmed-close-1';values=$first}
 $last=$null
 foreach($i in 2..3){
   if((Current-Ui) -ne 'modern'){throw 'actual repeat settings open failed'}
   Page 1;[void](Click-Visible 2202);[void](Click-Visible 2222)
   Start-Sleep -Milliseconds 350
   if($i -eq 2){Page 3;Start-Sleep -Milliseconds 250}
   $during=Own-Resources $p $exe;Row @{stage="resource-open-$i";values=$during}
   $closed=Close-SettingsActual;Row @{stage="resource-close-$i";values=$closed}
   if($null -ne $last -and ($closed.main_gdi -ne $last.main_gdi -or $closed.main_user -ne $last.main_user -or $closed.guard_gdi -ne $last.guard_gdi -or $closed.guard_user -ne $last.guard_user)){throw 'repeat closed window native resource counts did not stabilize'}
   $last=$closed
 }
 if($last.main_gdi -gt $first.main_gdi -or $last.main_user -gt $first.main_user){Row @{stage='cold-warm-native-resident-delta';first=$first;final=$last;qualification='repeat stable, first close not equal; no claim exact all objects released'}}
 $result.resource_close='PASS repeated warmed closed-window GDI/USER stability; memory/threads logged, not long-run leak proof'
 if((Current-Ui) -ne 'modern'){throw 'final actual settings open failed'}
}
function User-Theme([bool]$yes){
 Page 1
 if(Test-Pending $profile $contract){throw 'unexpected preexisting actual recovery record'}
 $before=Fields
 if($before.chasepaw_cursor_theme -ne '0'){throw 'actual theme expected initially OFF'}
 [void](Click-Visible 2167)
 $m=Wait-Modal $p $exe $contract 'confirm'
 if(!$m.HasOk -or !$m.HasCancel -or $m.DefaultButton -ne 2){throw 'actual enable prompt not Cancel default'}
 Assert-NoChange $before.sha256
 if(Test-Pending $profile $contract){throw 'pre-confirmation wrote recovery file'}
 [V120ThemeControl]::Answer($p,$exe,$m,($(if($yes){1}else{2})))
 $r=Wait-State $p $exe $profile $initial $reg ($(if($yes){'explicit-original-17-theme-enable'}else{'actual-cancel-default-preserves-original'})) ($(if($yes){'theme'}else{'original'})) $yes 1
 if($r.Contains('unobserved_hosted_arm') -and $r.unobserved_hosted_arm){$result.status='UNTESTED_HOSTED_ARM_CURSOR';throw 'actual ARM system role substitution unobservable'}
 Row $r
 if($yes){
   if(@(Children-Guard $p $exe).Count -ne 1){throw 'actual theme lacks production guard'}
   [void](Verify-PendingBackup $profile $contract $reg $root ('active-durable-backup-'+$records.Count))
 }else{if((Fields).sha256 -ne $before.sha256 -or (Test-Pending $profile $contract)){throw 'cancel mutated actual settings/record'}}
}
try{
 $initial=Snap-Roles;Check-AllRolesObservable $initial;$reg=Registry-Snapshot
 Write-Evidence (Redact-Registry $reg) (Join-Path $root 'original-scheme-hashes.json')
 if(Test-Pending $null $contract){throw 'refuse an already present recovery file in hosted account'}
 $profile=New-Profile $root 'profile'
 $p=Start-Owned $exe $profile
 $ui=Current-Ui
 if($ui -eq 'NO_CONTROL' -and $arch -eq 'arm64'){
    [V120ThemeControl]::Verify($p,$exe);$p.Kill();[void]$p.WaitForExit(10000);$p=$null
    $old=Get-OldReleaseFile (Join-Path $root 'old-release') exe $arch
    $other=New-Profile $root 'old-arm-observability'
    $p=Start-Owned $old.file $other
    $observable=Wait-Control $p $old.file
    Row @{stage='actual-arm-baseline-observability';old_sha256=$old.sha256;actual_old_control_observable=$observable;new_control_observable=$false}
    if($observable){throw 'old actual v1.2 control observed but candidate HWND unavailable'}
    $result.status='UNTESTED_HOSTED_ARM_DESKTOP';throw 'same hosted ARM desktop unavailable even for published official v1.2'
 }
 if($ui -eq 'UNTESTED_HOSTED_MENU' -or ($ui -eq 'LEGACY_FALLBACK' -and $arch -eq 'arm64')){$result.status='UNTESTED_HOSTED_'+$arch.ToUpperInvariant()+'_UI';throw "actual modern Settings accessibility not observed: $ui"}
 if($ui -ne 'modern'){throw "actual modern Settings not observed: $ui"}
 $result.actual_user_entry='PASS actual visible tray Settings via owned accessibility'
 [void](Wait-State $p $exe $profile $initial $reg 'default-OFF-unchanged' 'original' $false 1)
 Preview-And-Live
 Scroll-Audit
 Resource-Cycles
 User-Theme $false
 User-Theme $true
 $themed=Snap-Roles
 Page 2;Page 3;Page 1
 [void](Click-Visible 2216);[void](Assert-Selected 2216)
 if(!(Scheme-Same $themed (Snap-Roles))){throw 'local preview changed actual installed 17-theme roles'}
 [void](Click-Visible 2122);Row (Wait-State $p $exe $profile $initial $reg 'actual-LIVE-SystemDot-suspends-theme' 'original' $true 2)
 [void](Click-Visible 2121);Row (Wait-State $p $exe $profile $initial $reg 'actual-LIVE-System-reactivates-theme' 'theme' $true 1)
 [void](Click-Visible 2168);Row (Wait-State $p $exe $profile $initial $reg 'actual-recover-button-original-roles' 'original' $false 1)
 if(Test-Pending $profile $contract){throw 'explicit recovery left pending journal'}
 User-Theme $true
 [void](Close-SettingsActual)
 if(!(Scheme-AllTheme $initial (Snap-Roles))){throw 'closing settings changed active theme'}
 Row (Finish-Exit $p $exe $initial $reg $true);$p=$null
 if(!(Test-Pending $profile $contract)){throw 'guard crash recovery missing pending confirmation record'}
 $p=Start-Owned $exe $profile
 if(!(Wait-Control $p $exe)){throw 'candidate restart after guard not observed'}
 [void](Wait-Fields @{chasepaw_cursor_theme='0';pointer='1'})
 if(Test-Pending $profile $contract){throw 'restart recovery persisted OFF but journal not acknowledged'}
 Row (Wait-State $p $exe $profile $initial $reg 'actual-guard-restart-recovered-and-disabled' 'original' $false 1)
 Row (Finish-Exit $p $exe $initial $reg $false);$p=$null
 $result.theme_cancel_restore_guard='PASS real default Cancel, actual 17 roles/two 8-frame loads, preview isolation, SystemDot suspend, restore, actual kill+guard+restart'
 $result.status='PASS'
}catch{
 if($result.status -notlike 'UNTESTED_HOSTED_*'){$result.status='FAIL'}
 $result.error=$_.Exception.Message
 Write-Host ("V130_SCOPE "+$result.status+": "+$result.error)
 if($result.status -eq 'FAIL'){throw}
}finally{
 if($p -and !$p.HasExited){
  try{$owned=[V120ThemeControl]::Image($p);if($owned -eq $exe -or $owned.StartsWith((Join-Path $root 'old-release')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){[void][V120ThemeControl]::Close($p,$owned)}}catch{}
  if(!$p.HasExited){try{$owned=[V120ThemeControl]::Image($p);if($owned -eq $exe -or $owned.StartsWith((Join-Path $root 'old-release')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)){[V120ThemeControl]::Verify($p,$owned);$p.Kill();[void]$p.WaitForExit(10000)}}catch{}}
 }
 if($initial){
  try{
   Start-Sleep -Milliseconds 500
   $now=Snap-Roles
   if(!(Scheme-Same $initial $now)){$result.emergency_cleanup_used=$true;[void][V120ThemeControl]::ReloadScheme();Start-Sleep -Milliseconds 250;$now=Snap-Roles}
   $result.final_roles_exact=Scheme-Same $initial $now
   $after=Registry-Snapshot; $result.final_raw_registry_and_paths_exact=$after.sha256 -eq $reg.sha256
   Write-Evidence (Redact-Registry $after) (Join-Path $root 'final-scheme-hashes.json')
   if(!$result.final_roles_exact -or !$result.final_raw_registry_and_paths_exact -or $result.emergency_cleanup_used){$result.status='FAIL';$result.final_restore_error='original roles/registry differed or emergency fixture reload required; no product pass'}
  }catch{$result.status='FAIL';$result.final_restore_error=$_.Exception.Message}
 }
 $env:LOCALAPPDATA=$save
 Write-Evidence $result (Join-Path $root 'summary.json')
 if($result.status -eq 'FAIL'){throw 'v1.3 actual application QA failed; see raw evidence'}
}
