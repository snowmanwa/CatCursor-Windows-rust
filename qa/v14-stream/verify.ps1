param([Parameter(Mandatory)][string]$Target,[Parameter(Mandatory)][string]$Arch)
$ErrorActionPreference='Stop'
$source='0f1dddadf0749b22fbc23972d808971a2bedd417'
$base='64373b1ba99581bf34964a45234b0db642bc57a2'
if((git rev-parse HEAD).Trim() -eq $source){throw 'Expected dedicated QA commit, not product branch'}
if((git rev-parse "$source^{commit}").Trim() -ne $source){throw 'Source pin mismatch'}
if((git rev-parse "$base^{commit}").Trim() -ne $base){throw 'Base pin mismatch'}
$root=(Get-Location).Path
$proof=(New-Item -ItemType Directory -Force "$root/stream-proof").FullName
$baseDir="$env:RUNNER_TEMP/stream-base"
$srcDir="$env:RUNNER_TEMP/stream-candidate"
& "$root/tools/init-msvc.ps1" -TargetArch $Arch
if($LASTEXITCODE){throw 'MSVC init failed'}
rustc -vV | Set-Content "$proof/rust-version.txt"
cargo --version | Add-Content "$proof/rust-version.txt"
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber | ConvertTo-Json -Depth 3 | Set-Content "$proof/os.json"
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors | ConvertTo-Json -Depth 3 | Set-Content "$proof/cpu.json"
git worktree add --detach "$baseDir" $base
if($LASTEXITCODE){throw 'Base checkout failed'}
git worktree add --detach "$srcDir" $source
if($LASTEXITCODE){throw 'Source checkout failed'}
$probe="$root/qa/v14-stream/stream-probe.rs"
function Assert-Native([string]$stage){
 if($LASTEXITCODE -ne 0){throw "$stage failed ($LASTEXITCODE)"}
}
function Build-Source([string]$dir,[string]$name){
 Push-Location $dir
 try {
  # Cargo fingerprints are not safe across different worktrees with identical
  # package IDs and checkout mtimes. Use independently empty target directories.
  $env:CARGO_TARGET_DIR="$env:RUNNER_TEMP/stream-target-$name"
  if(Test-Path $env:CARGO_TARGET_DIR){throw "$name target directory was not fresh"}
  $want=if($name -eq 'base'){$base}else{$source}
  if((git rev-parse HEAD).Trim() -ne $want){throw "$name wrong source checkout"}
  $packBlob=(git rev-parse HEAD:src/m2/pack.rs).Trim()
  git diff --quiet -- src/m2/pack.rs
  if($LASTEXITCODE){throw "$name worktree pack source unexpectedly changed"}
  $wantBlob=if($name -eq 'candidate'){'e5adf3b7be44141d87840c3a900df62c245bcb43'}else{'3f5d346e1ca588c91767b8d227cc13ab7dfb0907'}
  if($packBlob -ne $wantBlob){throw "$name pack source bytes mismatch"}
  Write-Output "STREAM_BUILD_SOURCE variant=$name commit=$want pack_blob=$packBlob target_dir=$env:CARGO_TARGET_DIR"
  New-Item -ItemType Directory -Force 'examples' | Out-Null
  Copy-Item $probe 'examples/v14_stream_probe.rs'
  cargo build --locked --release --target $Target --bin CatCursorRust --example v14_stream_probe 2>&1 | Tee-Object "$proof/$name-build.log"
  Assert-Native "$name release compile"
  Copy-Item "$env:CARGO_TARGET_DIR/$Target/release/CatCursorRust.exe" "$proof/$name-app.exe"
  Copy-Item "$env:CARGO_TARGET_DIR/$Target/release/examples/v14_stream_probe.exe" "$proof/$name-probe.exe"
  # Candidate focused tests were independently compiled and passed in run
  # 53180290306 on this unchanged source; this rerun repairs only the invalid
  # release A/B caused by shared Cargo fingerprints.
 }finally{Pop-Location}
}
Build-Source $baseDir base
Build-Source $srcDir candidate
$hashes=@(Get-FileHash "$proof/base-app.exe","$proof/candidate-app.exe","$proof/base-probe.exe","$proof/candidate-probe.exe" -Algorithm SHA256)
$hashes | ConvertTo-Json -Depth 3 | Set-Content "$proof/build-sha.json"
if($hashes[0].Hash -eq $hashes[1].Hash -or $hashes[2].Hash -eq $hashes[3].Hash){throw 'Invalid A/B: baseline and candidate binaries unexpectedly identical'}
Write-Output "STREAM_DISTINCT_EXE base=$($hashes[0].Hash) candidate=$($hashes[1].Hash) probe_base=$($hashes[2].Hash) probe_candidate=$($hashes[3].Hash)"
# Render independent old/new implementations on the same native machine.
& "$proof/base-probe.exe" --render "$proof/base-render.jsonl" | Tee-Object "$proof/base-render.log"
Assert-Native "base actual realtime native renders"
& "$proof/candidate-probe.exe" --render "$proof/candidate-render.jsonl" | Tee-Object "$proof/candidate-render.log"
Assert-Native "candidate actual realtime native renders"
$l=@(Get-Content "$proof/base-render.jsonl")
$r=@(Get-Content "$proof/candidate-render.jsonl")
if($l.Count -ne $r.Count){throw "Native ledger row count differs: $($l.Count) vs $($r.Count)"}
for($i=0;$i -lt $l.Count;$i++){if($l[$i] -cne $r[$i]){
 Write-Output "FIRST_DIVERGENT_ROW index=$i"
 Write-Output "BASE $($l[$i])"
 Write-Output "CANDIDATE $($r[$i])"
 throw 'Command/BGRA/crop/cache identity mismatch'
}}
$last=$l[-1]|ConvertFrom-Json
Write-Output "STREAM_NATIVE_EXACT ordinary=$($last.ordinary) smoothed=$($last.smoothed) rows=$($l.Count) SHA=$((Get-FileHash "$proof/base-render.jsonl" -Algorithm SHA256).Hash)"
# Separate short-lived processes catch the OS' own peak commit in addition
# to current private bytes before, at, and after Pack release.
$sequence=@('base','candidate','candidate','base','base','candidate')
$pack=@()
for($i=0;$i -lt $sequence.Count;$i++){
 $name=$sequence[$i];$file="$proof/pack-$i-$name.json"
 & "$proof/$name-probe.exe" --packmem $file
 Assert-Native "pack memory $name"
 $v=Get-Content -Raw $file | ConvertFrom-Json
 $v|Add-Member -NotePropertyName variant -NotePropertyValue $name
 $v|Add-Member -NotePropertyName round -NotePropertyValue $i
 $pack+=$v
}
$pack | ConvertTo-Json -Depth 8 | Set-Content "$proof/pack-memory.json"
# WAV size and lossless Rust decode were measured on the identical,
# unchanged resources in 53180290306. Do not repeat them for this A/B repair.
# Actual program startup through the public executable's controlled benchmark.
# No cursor-theme mutation and a separate LOCALAPPDATA for every process.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class StreamProcessMemory {
 [StructLayout(LayoutKind.Sequential)] public struct Counters {
   public uint cb, faults;
   public UIntPtr peakWs, ws, peakPagedPool, pagedPool, peakNonPagedPool, nonPagedPool, pagefile, peakPagefile, privateBytes;
 }
 [DllImport("psapi.dll", SetLastError=true)]
 static extern bool GetProcessMemoryInfo(IntPtr process, ref Counters counters, uint bytes);
 public static ulong[] Read(IntPtr handle) {
   Counters c=new Counters(); c.cb=(uint)Marshal.SizeOf(typeof(Counters));
   if(!GetProcessMemoryInfo(handle, ref c, c.cb)) return null;
   return new ulong[]{c.privateBytes.ToUInt64(),c.peakPagefile.ToUInt64(),c.ws.ToUInt64()};
 }
}
'@
$actual=@()
foreach($i in 0..3){
 $name=@('base','candidate','candidate','base')[$i]
 $dir=(New-Item -ItemType Directory -Force "$proof/actual-$i-$name").FullName
 $local=(New-Item -ItemType Directory -Force "$dir/profile").FullName
 $start=New-Object System.Diagnostics.ProcessStartInfo
 $start.FileName="$proof/$name-app.exe";$start.Arguments='--benchmark'
 $start.WorkingDirectory=$dir;$start.UseShellExecute=$false;$start.EnvironmentVariables['LOCALAPPDATA']=$local
 $p=New-Object System.Diagnostics.Process
 $p.StartInfo=$start
 $timer=[Diagnostics.Stopwatch]::StartNew()
 if(!$p.Start()){throw "$name actual App failed to start"}
 $samples=[System.Collections.Generic.List[object]]::new()
 try{
  while(!$p.HasExited){
   $t=$timer.Elapsed.TotalMilliseconds
   if($t -gt 120000){throw "$name actual App timed out"}
   try{
    $v=[StreamProcessMemory]::Read($p.Handle)
    if($null -ne $v){$samples.Add([pscustomobject]@{ms=$t;private=$v[0];peakCommit=$v[1];ws=$v[2]})}
   }catch{if(!$p.HasExited){throw}}
   [Threading.Thread]::Sleep(5)
  }
  $p.WaitForExit()
  if($p.ExitCode -ne 0 -or !(Test-Path "$dir/benchmark.txt")){
    if(Test-Path "$dir/benchmark-error.txt"){Get-Content "$dir/benchmark-error.txt"}
    throw "$name actual App benchmark failed"
  }
 }finally{if(!$p.HasExited){$p.Kill();$p.WaitForExit()};$p.Dispose()}
 $samples | Export-Csv "$dir/memory.csv" -NoTypeInformation
 $early=@($samples | Where-Object {$_.ms -le 2000})
 $steady=@($samples | Where-Object {$_.ms -ge 3000 -and $_.ms -le 8000})
 if($early.Count -lt 3 -or $steady.Count -lt 3){throw 'Insufficient actual App samples'}
 $rec=[ordered]@{
  round=$i;variant=$name;sample_count=$samples.Count;early_samples=$early.Count;
  startup_os_peak_commit=($early | Measure-Object peakCommit -Maximum).Maximum;
  startup_sampled_private_peak=($early | Measure-Object private -Maximum).Maximum;
  total_os_peak_commit=($samples | Measure-Object peakCommit -Maximum).Maximum;
  steady_private_mean=($steady | Measure-Object private -Average).Average;
  last_private=$samples[-1].private;
  benchmark=(Get-Content -Raw "$dir/benchmark.txt")
 }
 $actual+=[pscustomobject]$rec
}
$actual | ConvertTo-Json -Depth 6 | Set-Content "$proof/actual-memory.json"
$actual | Format-Table round,variant,startup_os_peak_commit,steady_private_mean,total_os_peak_commit
Write-Output "STREAM_ASSET_STAGE_COMPLETE source=$source base=$base arch=$Arch"
