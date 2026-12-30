[CmdletBinding()]
param([ValidateSet('app','lifecycle','rabbit-pack')][string]$Mode='app')
$ErrorActionPreference='Stop'
$root=$PWD.Path
$vswhere=Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$vs=(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1)
if(!$vs){throw 'MSVC C++ tools unavailable'}
$vcvars=Join-Path $vs 'VC/Auxiliary/Build/vcvars64.bat'
$batch=Join-Path $env:RUNNER_TEMP 'catcursor-v081-msvc.cmd'
@('@echo off', ('call "'+$vcvars+'" >nul'), 'if errorlevel 1 exit /b 1', 'set') | Set-Content -Encoding ascii $batch
$lines=& cmd.exe /d /c $batch
if($LASTEXITCODE -ne 0){throw 'MSVC initialization failed'}
foreach($line in $lines){if($line -match '^([^=]+)=(.*)$'){[Environment]::SetEnvironmentVariable($Matches[1],$Matches[2],'Process')}}
$env:RUSTFLAGS='-C target-feature=+crt-static'
$results="$root/v081-$Mode"
New-Item -ItemType Directory -Force $results|Out-Null
rustc -vV | Tee-Object "$results/rust-version.txt"; if($LASTEXITCODE -ne 0){throw 'rustc failed'}
cargo -V | Tee-Object "$results/cargo-version.txt"; if($LASTEXITCODE -ne 0){throw 'cargo unavailable'}
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber | ConvertTo-Json | Set-Content "$results/runner-os.json"
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors | ConvertTo-Json | Set-Content "$results/runner-cpu.json"
$head=(git rev-parse HEAD).Trim();if($LASTEXITCODE -ne 0){throw 'git source hash failed'}
$head|Set-Content -Encoding ascii "$results/commit.txt"
$ex="$root/target/x86_64-pc-windows-msvc/release"
if($Mode -eq 'app'){
  cargo test --locked --release --target x86_64-pc-windows-msvc --bin CatCursorRust -- --test-threads=1 2>&1 | Tee-Object "$results/cargo-test.log"
  if($LASTEXITCODE -ne 0){throw 'production tests failed'}
  cargo build --locked --release --target x86_64-pc-windows-msvc --bin CatCursorRust --example v081_native_live_qa --example v081_scroll_qa --example ui_contract_qa 2>&1 | Tee-Object "$results/cargo-build.log"
  if($LASTEXITCODE -ne 0){throw 'candidate build failed'}
  $exe="$ex/CatCursorRust.exe";$v=[Diagnostics.FileVersionInfo]::GetVersionInfo($exe)
  if($v.ProductVersion -ne '0.8.1' -or $v.FileVersion -ne '0.8.1'){throw 'candidate version metadata mismatch'}
  $candidate="$results/candidate";New-Item -ItemType Directory $candidate|Out-Null
  Copy-Item $exe "$candidate/CatCursor-Rust-v0.8.1-candidate-Windows-x64.exe"
  $out="$candidate/CatCursor-Rust-v0.8.1-candidate-Windows-x64.exe"
  $hash=(Get-FileHash $out -Algorithm SHA256).Hash.ToLower()
  "$hash  CatCursor-Rust-v0.8.1-candidate-Windows-x64.exe"|Set-Content -Encoding ascii "$candidate/SHA256.txt"
  [ordered]@{version='0.8.1';source_commit=$head;sha256=$hash;bytes=(Get-Item $out).Length;runner='GitHub Windows Server 2025, not physical Win11';release=$false} | ConvertTo-Json | Set-Content -Encoding utf8 "$candidate/build-manifest.json"
  $dlls=& dumpbin /dependents $out; if($LASTEXITCODE -ne 0){throw 'PE dependency inspection failed'}
  $dlls|Set-Content "$candidate/pe-dependents.txt"
  # Native Windows system DLLs are allowed; MSVC runtime redistributable must not be external.
  if(($dlls -join "`n") -match '(?i)(VCRUNTIME|MSVCP|MSVCR)[0-9]+[^\s]*\.dll'){throw 'candidate imports dynamic C/C++ runtime'}
  $app="$results/app-proof";New-Item -ItemType Directory $app|Out-Null
  $env:LOCALAPPDATA="$app/localappdata";New-Item -ItemType Directory $env:LOCALAPPDATA|Out-Null
  foreach($argument in @('--benchmark','--benchmark-idle')){
    $dir="$app/$($argument.TrimStart('-'))";New-Item -ItemType Directory $dir|Out-Null
    $sw=[Diagnostics.Stopwatch]::StartNew();$samples=[Collections.Generic.List[object]]::new()
    $p=Start-Process $exe -WorkingDirectory $dir -ArgumentList $argument -PassThru
    try{
      while(!$p.HasExited){
        $p.Refresh();if($p.HasExited){break}
        $samples.Add([pscustomobject]@{elapsed_s=$sw.Elapsed.TotalSeconds;private_mib=$p.PrivateMemorySize64/1MB;working_mib=$p.WorkingSet64/1MB;cpu_s=$p.TotalProcessorTime.TotalSeconds;handles=$p.HandleCount;threads=$p.Threads.Count})
        if($sw.Elapsed.TotalSeconds -gt 90){throw "$argument timed out"};Start-Sleep -Milliseconds 250
      }
      if($p.ExitCode -ne 0){if(Test-Path "$dir/benchmark-error.txt"){Get-Content "$dir/benchmark-error.txt"};throw "$argument failed"}
      if(!(Test-Path "$dir/benchmark.txt")){throw "missing $argument output"};Get-Content "$dir/benchmark.txt"
    }finally{
      if(!$p.HasExited){Stop-Process $p.Id -Force}
      $samples.ToArray()|Export-Csv -NoTypeInformation "$dir/process.csv"
    }
  }
  $ui="$results/ui-proof";New-Item -ItemType Directory $ui|Out-Null
  $env:LOCALAPPDATA="$ui/localappdata";New-Item -ItemType Directory $env:LOCALAPPDATA|Out-Null
  Push-Location $ui
  try{
    & "$ex/examples/v081_native_live_qa.exe" 2>&1 | Tee-Object 'v081-native-live.log'
    if($LASTEXITCODE -ne 0){throw 'actual live settings native QA failed'}
    & "$ex/examples/ui_contract_qa.exe" 2>&1 | Tee-Object 'legacy-ui-contract.log'
    if($LASTEXITCODE -ne 0){throw 'legacy UI native contract failed'}
    & "$ex/examples/v081_scroll_qa.exe" fixed "$ui/scroll" 2>&1 | Tee-Object 'modern-scroll.log'
    if($LASTEXITCODE -ne 0){throw '15 animal scroll native regression failed'}
  }finally{Pop-Location}
}else{
  cargo build --locked --release --target x86_64-pc-windows-msvc --example v08_parallel_bake_qa 2>&1 | Tee-Object "$results/cargo-build.log"
  if($LASTEXITCODE -ne 0){throw 'parallel cache QA build failure'}
  if($Mode -eq 'lifecycle'){
    & "$ex/examples/v08_parallel_bake_qa.exe" --lifecycle "$results/cache" 2>&1 | Tee-Object "$results/lifecycle.log"
    if($LASTEXITCODE -ne 0){throw 'cancel, failure, warm restart or rapid target mismatch'}
  }else{
    & "$ex/examples/v08_parallel_bake_qa.exe" "$results/cache" 11 0.275 2>&1 | Tee-Object "$results/rabbit-pack.log"
    if($LASTEXITCODE -ne 0){throw 'representative rabbit persisted worker pack parity mismatch'}
  }
}
