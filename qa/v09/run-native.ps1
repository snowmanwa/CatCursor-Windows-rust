[CmdletBinding()]
param([ValidateSet('app','lifecycle','rabbit-pack','rollback')][string]$Mode='app',[ValidateSet('0.9.0','0.9.1','0.9.2','0.9.3','0.9.4')][string]$ExpectedVersion='0.9.0')
$ErrorActionPreference='Stop'
$root=$PWD.Path
$vswhere=Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs=(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1)
if(!$vs){throw 'MSVC C++ tools unavailable'}
$vcvars=Join-Path $vs 'VC/Auxiliary/Build/vcvars64.bat'
$batch=Join-Path $env:RUNNER_TEMP 'catcursor-v09-msvc.cmd'
@('@echo off', ('call "'+$vcvars+'" >nul'), 'if errorlevel 1 exit /b 1', 'set') | Set-Content -Encoding ascii $batch
$lines=& cmd.exe /d /c $batch
if($LASTEXITCODE -ne 0){throw 'MSVC initialization failed'}
foreach($line in $lines){if($line -match '^([^=]+)=(.*)$'){[Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process')}}
$env:RUSTFLAGS='-C target-feature=+crt-static'
$results="$root/v09-$Mode";New-Item -Force -ItemType Directory $results | Out-Null
rustc -vV | Tee-Object "$results/rust-version.txt";if($LASTEXITCODE -ne 0){throw 'rustc failed'}
cargo -V | Tee-Object "$results/cargo-version.txt";if($LASTEXITCODE -ne 0){throw 'cargo unavailable'}
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber | ConvertTo-Json | Set-Content "$results/runner-os.json"
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors | ConvertTo-Json | Set-Content "$results/runner-cpu.json"
$head=(git rev-parse HEAD).Trim();$head|Set-Content -Encoding ascii "$results/commit.txt"
$ex="$root/target/x86_64-pc-windows-msvc/release"
function Run-AppBench([string]$exe,[string]$argument,[string]$dir){
 New-Item -Force -ItemType Directory $dir|Out-Null
 $sw=[Diagnostics.Stopwatch]::StartNew();$samples=[Collections.Generic.List[object]]::new()
 $p=Start-Process $exe -WorkingDirectory $dir -ArgumentList $argument -PassThru
 try{
  while(!$p.HasExited){
   $p.Refresh();if($p.HasExited){break}
   $samples.Add([pscustomobject]@{elapsed_s=$sw.Elapsed.TotalSeconds;private_mib=$p.PrivateMemorySize64/1MB;working_mib=$p.WorkingSet64/1MB;cpu_s=$p.TotalProcessorTime.TotalSeconds;handles=$p.HandleCount;threads=$p.Threads.Count})
   if($sw.Elapsed.TotalSeconds -gt 120){throw "$argument timed out"};Start-Sleep -Milliseconds 250
  }
  if($p.ExitCode -ne 0){if(Test-Path "$dir/benchmark-error.txt"){Get-Content "$dir/benchmark-error.txt"};throw "$argument exit $($p.ExitCode)"}
  if(!(Test-Path "$dir/benchmark.txt")){throw "missing $argument output"};Get-Content "$dir/benchmark.txt"
 }finally{if(!$p.HasExited){Stop-Process $p.Id -Force};$samples.ToArray()|Export-Csv -NoTypeInformation "$dir/process.csv"}
}
if($Mode -eq 'app'){
 cargo test --locked --release --target x86_64-pc-windows-msvc --bin CatCursorRust -- --test-threads=1 2>&1|Tee-Object "$results/cargo-test.log"
 if($LASTEXITCODE -ne 0){throw 'production unit tests failed'}
 cargo build --locked --release --target x86_64-pc-windows-msvc --bin CatCursorRust --example v081_native_live_qa --example v081_scroll_qa --example ui_contract_qa 2>&1|Tee-Object "$results/cargo-build.log"
 if($LASTEXITCODE -ne 0){throw 'candidate build failed'}
 $exe="$ex/CatCursorRust.exe";$v=[Diagnostics.FileVersionInfo]::GetVersionInfo($exe)
 if($v.ProductVersion -ne $ExpectedVersion -or $v.FileVersion -ne $ExpectedVersion){throw 'candidate version metadata mismatch'}
 $candidate="$results/candidate";New-Item -Force -ItemType Directory $candidate|Out-Null
 $dlls=& dumpbin /dependents $exe;if($LASTEXITCODE -ne 0){throw 'PE dependency inspection failed'}
 $dlls|Set-Content "$candidate/pe-dependents.txt"
 if(($dlls -join "`n") -match '(?i)(VCRUNTIME|MSVCP|MSVCR)[0-9]+[^\s]*\.dll'){throw 'candidate depends on dynamic MSVC runtime'}
 # Record size failure without losing real app/UI diagnostics.
 & python (Join-Path $PSScriptRoot 'package-candidate.py') --exe $exe --root $root --out $candidate
 $sizeExit=$LASTEXITCODE
 $app="$results/app-proof";New-Item -Force -ItemType Directory $app|Out-Null
 $env:LOCALAPPDATA="$app/localappdata";New-Item -Force -ItemType Directory $env:LOCALAPPDATA|Out-Null
 foreach($arg in @('--benchmark','--benchmark-idle','--benchmark-sleep')){Run-AppBench $exe $arg "$app/$($arg.TrimStart('-'))"}
 $ui="$results/ui-proof";New-Item -Force -ItemType Directory $ui|Out-Null
 $env:LOCALAPPDATA="$ui/localappdata";New-Item -Force -ItemType Directory $env:LOCALAPPDATA|Out-Null
 Push-Location $ui
 try{
  & "$ex/examples/v081_native_live_qa.exe" 2>&1|Tee-Object 'native-live.log';if($LASTEXITCODE -ne 0){throw 'actual settings native harness failed'}
  & "$ex/examples/ui_contract_qa.exe" 2>&1|Tee-Object 'legacy-ui-contract.log';if($LASTEXITCODE -ne 0){throw 'legacy native controls failed'}
  & "$ex/examples/v081_scroll_qa.exe" fixed "$ui/scroll" 2>&1|Tee-Object 'scroll.log';if($LASTEXITCODE -ne 0){throw 'native scroll/scale/theme harness failed'}
 }finally{Pop-Location}
 if($sizeExit -ne 0){throw 'actual app packed ZIP exceeds 3.8 MB or package integrity failed'}
}elseif($Mode -eq 'rollback'){
 & (Join-Path $PSScriptRoot 'run-rollback.ps1') -OutDir $results
}else{
 cargo build --locked --release --target x86_64-pc-windows-msvc --example v08_parallel_bake_qa 2>&1|Tee-Object "$results/cargo-build.log"
 if($LASTEXITCODE -ne 0){throw 'parallel cache QA build failure'}
 if($Mode -eq 'lifecycle'){
  & "$ex/examples/v08_parallel_bake_qa.exe" --lifecycle "$results/cache" 2>&1|Tee-Object "$results/lifecycle.log";if($LASTEXITCODE -ne 0){throw 'cache lifecycle regression'}
 }else{
  & "$ex/examples/v08_parallel_bake_qa.exe" "$results/cache" 11 0.275 2>&1|Tee-Object "$results/rabbit-pack.log";if($LASTEXITCODE -ne 0){throw 'rabbit persisted worker pack parity mismatch'}
 }
}
