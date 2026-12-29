[CmdletBinding()]
param(
 [Parameter(Mandatory=$true)][string]$Candidate,
 [Parameter(Mandatory=$true)][string]$OutDir,
 [string]$PinnedUpstream,
 [switch]$RunDpi,
 [switch]$RunFullCache,
 [switch]$RunBenchmark
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$src=(Resolve-Path -LiteralPath $Candidate).Path
$out=[IO.Path]::GetFullPath($OutDir)
if(Test-Path -LiteralPath $out){throw "Use a new exclusive QA output directory: $out"}
New-Item -ItemType Directory -Path $out | Out-Null
$stage=Join-Path $out 'stage';New-Item -ItemType Directory $stage|Out-Null
foreach($p in @('Cargo.toml','Cargo.lock','build.rs','src','examples','assets','resources','tests','qa','qa-final')){
 Copy-Item -LiteralPath (Join-Path $src $p) -Destination $stage -Recurse
}
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'v04_policy_qa.rs') -Destination (Join-Path $stage 'examples/v04_policy_qa.rs')
# Probe uses an exact copy of production update source, with only a QA test seam
# appended. The app's actual src/updates.rs remains untouched and hash-recorded.
$support=Join-Path $stage 'examples/v04_qa_support';New-Item -ItemType Directory $support|Out-Null
Copy-Item -LiteralPath (Join-Path $stage 'src/updates.rs') -Destination (Join-Path $support 'updates.rs')
[IO.File]::AppendAllText((Join-Path $support 'updates.rs'),([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'updates-probe-tail.rs'))),[Text.UTF8Encoding]::new($false))

$rows=[Collections.Generic.List[object]]::new()
$hashes=Get-ChildItem (Join-Path $src 'src'),(Join-Path $src 'resources') -File -Recurse|Sort-Object FullName|ForEach-Object{[ordered]@{path=$_.FullName.Substring($src.Length+1).Replace('\','/');sha256=(Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}}
$hashes|ConvertTo-Json -Depth 4|Set-Content -Encoding utf8 (Join-Path $out 'candidate-source-sha256.json')
function Step([string]$Name,[scriptblock]$Body){
 $sw=[Diagnostics.Stopwatch]::StartNew();$ok=$true;$err=''
 try {& $Body} catch{$ok=$false;$err=$_.Exception.Message;Write-Warning "$Name : $err"}
 $rows.Add([pscustomobject]@{name=$Name;ok=$ok;seconds=$sw.Elapsed.TotalSeconds;error=$err})
}
function Exec([string]$file,[string[]]$args0,[string]$log){
 & $file @args0 2>&1 | Tee-Object -FilePath $log
 if($LASTEXITCODE -ne 0){throw "$file [$($args0 -join ' ')] exited $LASTEXITCODE"}
}
$oldAppdata=$env:LOCALAPPDATA;$oldRustflags=$env:RUSTFLAGS;$oldTargetDir=$env:CARGO_TARGET_DIR
$env:LOCALAPPDATA=Join-Path $out 'isolated-appdata';New-Item -ItemType Directory $env:LOCALAPPDATA|Out-Null
$env:CARGO_TARGET_DIR=Join-Path $stage 'target'
$env:RUSTFLAGS='-C target-feature=+crt-static'
Push-Location $stage
try{
 Step 'toolchain' {Exec 'rustc' @('-vV') (Join-Path $out 'rustc.log');Exec 'cargo' @('-V') (Join-Path $out 'cargo.log')}
 Step 'production_unit_tests_windows_msvc'{
  Exec 'cargo' @('test','--locked','--release','--target','x86_64-pc-windows-msvc','--bin','CatCursorRust','--','--test-threads=1') (Join-Path $out 'production-unit-tests.log')
 }
 # The executable is actual source (test probe imports modules, not mocked copies).
 Step 'build_production_and_probe' {
  Copy-Item -LiteralPath (Join-Path $stage 'qa-final/matrix_cache.rs') -Destination (Join-Path $stage 'examples/matrix_cache.rs')
  Exec 'cargo' @('build','--locked','--release','--target','x86_64-pc-windows-msvc','--bin','CatCursorRust','--example','v04_policy_qa','--example','command_truth','--example','live_raster','--example','matrix_cache','--example','cache_qa') (Join-Path $out 'build.log')
 }
 $exeRoot=Join-Path $stage 'target/x86_64-pc-windows-msvc/release'
 Step 'feature_policy_and_motion_integration' {
  Exec (Join-Path $exeRoot 'examples/v04_policy_qa.exe') @((Join-Path $out 'policy-fixtures')) (Join-Path $out 'v04-policy-probe.log')
 }
 if($RunDpi){
  Step 'dpi_180x3_exact_command_crop_cache'{
   if(!$PinnedUpstream){throw 'Require explicit existing pinned native renderer reference checkout'}
   $up=(Resolve-Path -LiteralPath $PinnedUpstream).Path
   $actual=(& git -C $up rev-parse HEAD).Trim()
   if($LASTEXITCODE -ne 0 -or $actual -notin @('96d3ba0cdf69181f7e100f278c1098d9a8d170eb','7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d')){throw "Incorrect pinned renderer oracle $actual"}
   # The candidate native build script enforces its own exact commit and clean header tree.
   $actual|Set-Content -Encoding ascii (Join-Path $out 'native-oracle-commit.txt')
   $builder=if($actual -eq '7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d'){Join-Path $stage 'qa/v16/build-native.ps1'}else{Join-Path $stage 'qa/native/build-native.ps1'}
   & $builder -Upstream $up -OutDir (Join-Path $out 'native-reference')
   $qa=Join-Path $stage 'qa-final'
   Copy-Item (Join-Path $out 'native-reference/native_truth.exe') (Join-Path $qa 'native_truth.exe')
   foreach($n in @('command_truth','live_raster','matrix_cache')){Copy-Item (Join-Path $exeRoot "examples/$n.exe") (Join-Path $qa "$n.exe")}
   Exec 'python' @((Join-Path $qa 'run-dpi.py'),'--out',(Join-Path $out 'dpi-results'),'--cache-exe',(Join-Path $qa 'matrix_cache.exe')) (Join-Path $out 'dpi.log')
   $r=Get-Content -LiteralPath (Join-Path $out 'dpi-results/report.json') -Raw|ConvertFrom-Json
   if($r.row_count -ne 540 -or $r.pass_count -ne 540 -or !$r.cache_entry_tested -or $r.odd_crop_origin_cases -lt 1){throw 'Incomplete DPI evidence'}
  }
 }else{$rows.Add([pscustomobject]@{name='dpi_180x3_exact_command_crop_cache';ok=$null;seconds=0;error='not requested; NOT PASS'})}
 if($RunFullCache){
  Step 'full_1698_cache_migration_cancel_reopen' {
   Exec (Join-Path $exeRoot 'examples/cache_qa.exe') @((Join-Path $out 'cache-results')) (Join-Path $out 'cache.log')
  }
 }else{$rows.Add([pscustomobject]@{name='full_1698_cache_migration_cancel_reopen';ok=$null;seconds=0;error='not requested; NOT PASS'})}
 if($RunBenchmark){
  Step 'actual_exe_pacing_and_sleep'{
   & (Join-Path $PSScriptRoot 'run-bench.ps1') -Exe (Join-Path $exeRoot 'CatCursorRust.exe') -OutDir (Join-Path $out 'benchmark-results')
  }
 }else{$rows.Add([pscustomobject]@{name='actual_exe_pacing_and_sleep';ok=$null;seconds=0;error='not requested; NOT PASS'})}
 if(Test-Path (Join-Path $exeRoot 'CatCursorRust.exe')){Get-FileHash (Join-Path $exeRoot 'CatCursorRust.exe') -Algorithm SHA256|ConvertTo-Json|Set-Content -Encoding utf8 (Join-Path $out 'exe-sha256.json')}
}finally{
 Pop-Location
 $env:LOCALAPPDATA=$oldAppdata;$env:RUSTFLAGS=$oldRustflags;$env:CARGO_TARGET_DIR=$oldTargetDir
}
$summary=[ordered]@{scope='Windows MSVC source tests, deterministic policy fixtures and opt-in actual headless regressions';physical_audio='NOT RUN unless separately documented by a real-device test';fullscreen_foreground='deterministic policy and state transitions; interactive exclusive fullscreen/UAC/monitor hardware not certified';update='deterministic transport/policy; no uncontrolled network calls';steps=$rows.ToArray();passed=@($rows|Where-Object{$_.ok -eq $true}).Count;failed=@($rows|Where-Object{$_.ok -eq $false}).Count;skipped=@($rows|Where-Object{$null -eq $_.ok}).Count}
$summary|ConvertTo-Json -Depth 6|Set-Content -Encoding utf8 (Join-Path $out 'report.json')
$rows|Format-Table
if($summary.failed -gt 0){throw 'v0.4 QA failed; see report.json'}
