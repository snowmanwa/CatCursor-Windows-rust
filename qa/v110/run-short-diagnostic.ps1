[CmdletBinding()]
param([Parameter(Mandatory)][string]$CandidateExe,[Parameter(Mandatory)][string]$BuildProof,[Parameter(Mandatory)][string]$OutDir)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne 'X64'){throw 'disposable native x64 hosted runner required'}
$root=[IO.Path]::GetFullPath($OutDir)
if(Test-Path $root){throw 'fresh output required'}
New-Item -ItemType Directory $root|Out-Null
$candidate=(Resolve-Path -LiteralPath $CandidateExe).Path
$proof=Get-Content -Raw $BuildProof|ConvertFrom-Json
$candidateSha=(Get-FileHash $candidate -Algorithm SHA256).Hash.ToLowerInvariant()
if($proof.source_commit -ne (git rev-parse HEAD).Trim() -or $proof.version -ne '1.1.0' -or $proof.architecture -ne 'x64' -or $proof.exe.sha256 -ne $candidateSha -or $proof.exe.bytes -ne (Get-Item $candidate).Length){throw 'exact candidate evidence mismatch'}
$oldSha='1ebd57bf7936e5417df43f19280b49b33488c1ddf516951a259152b929ac5a60'
$old=Join-Path $root 'ChasePaw-v1.0.1-Windows-x64.exe'
curl.exe -fL --retry 3 'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64.exe' -o $old
if($LASTEXITCODE -ne 0 -or (Get-FileHash $old -Algorithm SHA256).Hash.ToLowerInvariant() -ne $oldSha){throw 'public v1.0.1 binary mismatch'}
$harness=Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot '../v09/perf-app.ps1')
function Replace-Anchor($from,$to){if(!$script:harness.Contains($from)){throw "frozen harness anchor missing: $from"};$script:harness=$script:harness.Replace($from,$to)}
Replace-Anchor '      $f=[IO.File]::OpenRead($file.FullName)' ('      if(!(Test-Path -LiteralPath ([IO.Path]::ChangeExtension($file.FullName,''.ccri'')))){continue}'+[Environment]::NewLine+'      $f=[IO.File]::OpenRead($file.FullName)')
Replace-Anchor "[ValidateSet('all','active60','idle','baked-warm','warm-seed','normal-cold')]" "[ValidateSet('all','active60','idle','baked-warm','warm-seed','normal-cold','sleep-wake')]"
$line="  if(`$ControlledPhase -in @('all','idle')){Benchmark 'idle' '--benchmark-idle' (Join-Path `$out 'idle-appdata') 23 `$false}"
Replace-Anchor $line ($line+[Environment]::NewLine+"  if(`$ControlledPhase -eq 'sleep-wake'){Benchmark 'sleep-wake' '--benchmark-sleep' (Join-Path `$out 'sleep-appdata') 68 `$false}")
$copy='      Copy-Item -LiteralPath $seed -Destination (Join-Path $dst ([IO.Path]::GetFileName($seed)))'
$add=@'
       $side=[IO.Path]::ChangeExtension($seed,'.ccri')
       if(!(Test-Path -LiteralPath $side)){throw 'real seed sidecar missing'}
       $copyPack=Join-Path $dst ([IO.Path]::GetFileName($seed))
       Copy-Item -LiteralPath $side -Destination ([IO.Path]::ChangeExtension($copyPack,'.ccri'))
       (Get-Item -LiteralPath $copyPack).LastWriteTimeUtc=(Get-Item -LiteralPath $seed).LastWriteTimeUtc
'@
Replace-Anchor $copy ($copy+[Environment]::NewLine+$add)

# Additional supplemental native counters, same GetProcessTimes CPU metric.
$nativeCounters=@'
  [StructLayout(LayoutKind.Sequential)] private struct IOCTR {public ulong reads,writes,other,readBytes,writeBytes,otherBytes;}
  [DllImport("kernel32",SetLastError=true)] private static extern bool GetProcessTimes(IntPtr h,out ulong create,out ulong exit,out ulong kernel,out ulong user);
  [DllImport("kernel32",SetLastError=true)] private static extern bool QueryProcessCycleTime(IntPtr h,out ulong cycles);
  [DllImport("kernel32",SetLastError=true)] private static extern bool GetProcessIoCounters(IntPtr h,out IOCTR c);
  [DllImport("kernel32",SetLastError=true)] private static extern bool GetSystemTimes(out ulong idle,out ulong kernel,out ulong user);
  public static ulong[] Counters(IntPtr h) {
    ulong create,exit,k,u,cyc,idle,sk,su; IOCTR io;
    if(!GetProcessTimes(h,out create,out exit,out k,out u)||!QueryProcessCycleTime(h,out cyc)||!GetProcessIoCounters(h,out io)||!GetSystemTimes(out idle,out sk,out su)) throw new InvalidOperationException("supplemental process or system counters unavailable");
    return new ulong[]{k,u,cyc,io.reads,io.readBytes,idle,sk,su};
  }
'@
Replace-Anchor '  public static string ImagePath(IntPtr handle){' ($nativeCounters+[Environment]::NewLine+'  public static string ImagePath(IntPtr handle){')
Replace-Anchor '  [pscustomobject]@{phase=$phase;seconds=[Math]::Round($elapsed,4);private_mib=' ('  $nc=[CatCursorV18QaNative]::Counters($p.Handle)'+[Environment]::NewLine+'  [pscustomobject]@{kernel_100ns=$nc[0];user_100ns=$nc[1];process_cycles=$nc[2];read_ops=$nc[3];read_bytes=$nc[4];sys_idle_100ns=$nc[5];sys_kernel_100ns=$nc[6];sys_user_100ns=$nc[7];phase=$phase;seconds=[Math]::Round($elapsed,4);private_mib=')
$h=Join-Path $root 'seed-and-benchmark.ps1';Set-Content -Encoding utf8 -LiteralPath $h $harness
Add-Type -Path (Join-Path $PSScriptRoot 'short-native-motion-driver.cs')
$plan=[ordered]@{purpose='short diagnostic only; protocol not final performance gate';source=(git rev-parse HEAD).Trim();baseline='aa30219070d7bbafbfde1538c5f12e438d423ff0';baseline_sha=$oldSha;candidate_sha=$candidateSha;version='1.1.0';normal_groups=2;normal_measure_seconds=12;normal_prewarm_seconds=12;normal_variants=@('baseline','baseline-repeat','classic','enhanced');settings='black/78/system pointer, 60fps, sound/update/autoquiet disabled; enhanced_interaction=1 only enhanced';trajectory='actual hosted normal desktop SetCursorPos 60Hz one complete non-circle Lissajous, no clicks';physical_win11_tested=$false;no_outlier_exclusion=$true;cpu_metric_unchanged=$true;cycles_supplementary=$true;original_failed_run=53142825372;original_evidence=18402654921;baseline_repeat_same_bytes=$true}
$plan|ConvertTo-Json -Depth 5|Set-Content (Join-Path $root 'plan.json')
Get-CimInstance Win32_OperatingSystem|Select Caption,Version,BuildNumber|ConvertTo-Json|Set-Content (Join-Path $root 'os.json')
Get-CimInstance Win32_Processor|Select Name,NumberOfCores,NumberOfLogicalProcessors|ConvertTo-Json|Set-Content (Join-Path $root 'cpu.json')
# The only cold bake here is generated by the actual published v1.0.1 binary.
$seedDir=Join-Path $root 'seed';& pwsh -NoProfile -File $h -Exe $old -ExpectedSha256 $oldSha -OutDir $seedDir -ControlledPhase warm-seed -Coat 0 -Size 78
if($LASTEXITCODE -ne 0){throw 'actual v1.0.1 cache seed failed'}
$pack=Get-Content -Raw (Join-Path $seedDir 'benchmark-warm-prepare/baked-pack.json')|ConvertFrom-Json
$profile=Join-Path $seedDir 'benchmark-warm-appdata';$prefs=Join-Path $profile 'CatCursorPure/preferences.txt'
$side=[IO.Path]::ChangeExtension($pack.path,'.ccri')
if(!(Test-Path -LiteralPath $side)){throw 'cache index not generated'}
$seed=[ordered]@{profile=$profile;pack=$pack.path;pack_sha=$pack.sha256;pack_stamp=(Get-Item -LiteralPath $pack.path).LastWriteTimeUtc.Ticks;side=$side;side_sha=(Get-FileHash -LiteralPath $side -Algorithm SHA256).Hash.ToLowerInvariant()}
$seed|ConvertTo-Json|Set-Content (Join-Path $root 'seed.json')
function Verify-Pack{
 if((Get-FileHash $seed.pack -Algorithm SHA256).Hash.ToLowerInvariant() -ne $seed.pack_sha -or (Get-Item -LiteralPath $seed.pack).LastWriteTimeUtc.Ticks -ne $seed.pack_stamp -or (Get-FileHash $seed.side -Algorithm SHA256).Hash.ToLowerInvariant() -ne $seed.side_sha){throw 'exact old pack or side index rewritten'}
 if(@(Get-ChildItem (Split-Path $seed.pack) -Filter '*.ccrp' -File).Count -ne 1 -or @(Get-ChildItem (Split-Path $seed.pack) -Filter 'staging-*' -File).Count -ne 0){throw 'unexpected second bake or staging file'}
}
function Target([string]$who){if($who -in @('baseline','baseline-repeat')){return @{exe=$old;sha=$oldSha}};return @{exe=$candidate;sha=$candidateSha}}
$orders=@(@('baseline','baseline-repeat','classic','enhanced'),@('enhanced','classic','baseline-repeat','baseline'))
$savedLocal=$env:LOCALAPPDATA
for($i=1;$i -le 2;$i++){
 $order=$orders[$i-1]
 foreach($who in $order){
  Verify-Pack
  $t=Target $who;$dir=Join-Path $root "normal/pair-$i/$who";New-Item -Force -ItemType Directory $dir|Out-Null
  $env:LOCALAPPDATA=$profile
  $lines=@('black','78','0','fps=60','sounds=0','opacity=100','pointer=1','baked=1','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0',('enhanced_interaction='+[int]($who -eq 'enhanced')))
  $lines|Set-Content -Encoding ascii -LiteralPath $prefs
  $other=@(Get-Process|Where-Object{$_.ProcessName -like 'CatCursor*' -or $_.ProcessName -like 'ChasePaw*'})
  if($other.Count -ne 0){throw 'unrelated or lingering pet process'}
  $p=$null
  try{
   Write-Host "NORMAL $i $who (12s warmup +12s diagnostic)"
   $p=Start-Process -FilePath $t.exe -WorkingDirectory $dir -PassThru
   $m=[ChasePawShortDiagnostic]::Measure($p,$t.exe,12,12,(Join-Path $dir 'samples.csv'))
   if(!$m.CursorRestored -or ![ChasePawShortDiagnostic]::CloseOwned($p,$t.exe)){throw 'native desktop cursor/close failed'}
   $m.OwnedProcessClosed=$true;Verify-Pack
   $motion=[ordered]@{};foreach($f in $m.GetType().GetFields()){$motion[$f.Name]=$f.GetValue($m)}
   [ordered]@{version=$who;pair=$i;order=$order;binary_sha=$t.sha;pack_sha=$seed.pack_sha;side_sha=$seed.side_sha;motion=$motion;cpu_one_core_pct=(100*$m.CpuSeconds/$m.EffectiveSeconds);profile_interaction=($who -eq 'enhanced');physical_win11_tested=$false}|ConvertTo-Json -Depth 5|Set-Content (Join-Path $dir 'result.json')
   Get-Content (Join-Path $dir 'result.json')
  }finally{
   if($p -and !$p.HasExited){try{[void][ChasePawShortDiagnostic]::CloseOwned($p,$t.exe)}catch{};if(!$p.HasExited){$p.Kill();[void]$p.WaitForExit(5000)}}
   $env:LOCALAPPDATA=$savedLocal
  }
  Start-Sleep -Seconds 2
 }
}

# Short balanced active/idle benchmark diagnostics. The exact same public
# baseline is run twice per group to estimate same-binary host variability.
foreach($phase in @('active60','idle')){
 for($i=1;$i -le 2;$i++){
  $order=if($i%2){@('baseline','baseline-repeat','classic')}else{@('classic','baseline-repeat','baseline')}
  foreach($who in $order){
   $t=Target $who;$dir=Join-Path $root "controlled/$phase/pair-$i/$who"
   $params=@{Exe=$t.exe;ExpectedSha256=$t.sha;OutDir=$dir;ControlledPhase=$phase;Coat=0;Size=78}
   Write-Host "CONTROLLED $phase $i $who"
   & $h @params
   if(!$?){throw "controlled $phase $i $who failed"}
   Verify-Pack
  }
 }
}
python (Join-Path $PSScriptRoot 'analyze-short-diagnostic.py') --root $root
if($LASTEXITCODE -ne 0){throw 'short diagnostic evidence incomplete'}
