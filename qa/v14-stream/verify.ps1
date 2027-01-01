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
$env:CARGO_TARGET_DIR="$env:RUNNER_TEMP/stream-target"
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
  New-Item -ItemType Directory -Force 'examples' | Out-Null
  Copy-Item $probe 'examples/v14_stream_probe.rs'
  cargo build --locked --release --target $Target --bin CatCursorRust --example v14_stream_probe 2>&1 | Tee-Object "$proof/$name-build.log"
  Assert-Native "$name release compile"
  Copy-Item "$env:CARGO_TARGET_DIR/$Target/release/CatCursorRust.exe" "$proof/$name-app.exe"
  Copy-Item "$env:CARGO_TARGET_DIR/$Target/release/examples/v14_stream_probe.exe" "$proof/$name-probe.exe"
  if($name -eq 'candidate'){
   cargo test --locked --release --target $Target --bin CatCursorRust v14_stream_ -- --nocapture --test-threads=1 2>&1 | Tee-Object "$proof/stream-tests.log"
   Assert-Native "stream tests"
   $testlog=(Get-Content -Raw "$proof/stream-tests.log")
   if($testlog -notmatch 'test result: ok\.\s+4 passed;\s+0 failed' -or $testlog -notmatch 'STREAM_POOL_EXACT frames=18258 tails=1685 skins=15'){throw 'Focused test proof incomplete'}
  }
 }finally{Pop-Location}
}
Build-Source $baseDir base
Build-Source $srcDir candidate
Get-FileHash "$proof/base-app.exe","$proof/candidate-app.exe","$proof/base-probe.exe","$proof/candidate-probe.exe" -Algorithm SHA256 | ConvertTo-Json -Depth 3 | Set-Content "$proof/build-sha.json"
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
# Resource-size measurement of actual pinned WAV bytes. No source/resource
# change, no audio playback and no private PCM resident buffer in production.
Push-Location $srcDir
try { & "$proof/candidate-probe.exe" --sound "$proof/wav-account.json"; Assert-Native "sound compression proof"} finally {Pop-Location}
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
