param([Parameter(Mandatory=$true)][string]$OldExe,[Parameter(Mandatory=$true)][string]$NewExe)
$ErrorActionPreference="Stop"
$rows=@()
$work=Join-Path $PSScriptRoot "perf-results";New-Item -Force -ItemType Directory $work|Out-Null
$oldEnv=$env:LOCALAPPDATA
$logicalCpu=[Environment]::ProcessorCount
try {
 foreach($pair in @(@("v0.1.0-hybrid",$OldExe),@("v0.3.0-realtime-v6",$NewExe))){
  $version=$pair[0];$exe=(Resolve-Path -LiteralPath $pair[1]).Path
  foreach($mode in @("--benchmark","--benchmark-idle","--benchmark-baked")){
   $name="$version-$($mode.TrimStart('-'))";$dir=Join-Path $work $name;New-Item -Force -ItemType Directory $dir|Out-Null
   $env:LOCALAPPDATA=Join-Path $dir "isolated-appdata";New-Item -Force -ItemType Directory $env:LOCALAPPDATA|Out-Null
   Remove-Item (Join-Path $dir "benchmark.txt"),(Join-Path $dir "benchmark-error.txt") -ErrorAction SilentlyContinue
   $p=Start-Process -FilePath $exe -ArgumentList $mode -WorkingDirectory $dir -PassThru
   $sw=[Diagnostics.Stopwatch]::StartNew()
   $measure=@()
   while(!$p.HasExited -and $sw.Elapsed.TotalSeconds -lt 120){
    try {$p.Refresh();$measure+=[pscustomobject]@{t=$sw.Elapsed.TotalSeconds;CPU=$p.TotalProcessorTime.TotalSeconds;WorkingSet=$p.WorkingSet64;Private=$p.PrivateMemorySize64}}catch{}
    Start-Sleep -Milliseconds 200
   }
   if(!$p.HasExited){$p.Kill();$p.WaitForExit();$status="timeout"}else{$p.WaitForExit();$status=$p.ExitCode}
   $benchFile=Join-Path $dir "benchmark.txt";$errorFile=Join-Path $dir "benchmark-error.txt"
   $txt=if(Test-Path $benchFile){Get-Content $benchFile -Raw}else{""}
   $err=if(Test-Path $errorFile){Get-Content $errorFile -Raw}else{""}
   $idleCPU=$null;$idleCPUAll=$null;$idleRSS=$null;$idlePrivate=$null
   if($mode -eq "--benchmark-idle"){
    $sleep=@($measure|Where-Object {$_.t -ge 10 -and $_.t -le 17})
    if($sleep.Count -gt 1){$a=$sleep[0];$b=$sleep[-1];$idleCPU=100*($b.CPU-$a.CPU)/($b.t-$a.t);$idleCPUAll=$idleCPU/$logicalCpu;$idleRSS=[math]::Round((($sleep|Measure-Object WorkingSet -Average).Average)/1MB,3);$idlePrivate=[math]::Round((($sleep|Measure-Object Private -Average).Average)/1MB,3)}
   }
   $row=[pscustomobject]@{Version=$version;Mode=$mode;ExitStatus=$status;ExeSHA256=(Get-FileHash -Algorithm SHA256 $exe).Hash;LogicalCPU=$logicalCpu;Samples=$measure.Count;PeakSampledRSSMiB=[math]::Round((($measure|Measure-Object WorkingSet -Maximum).Maximum)/1MB,3);PeakSampledPrivateMiB=[math]::Round((($measure|Measure-Object Private -Maximum).Maximum)/1MB,3);SleepCPUPercentOneLogicalCore=$idleCPU;SleepCPUPercentWholeMachine=$idleCPUAll;SleepMeanRSSMiB=$idleRSS;SleepMeanPrivateMiB=$idlePrivate;Benchmark=$txt;Error=$err}
   $rows+=$row;$measure|Export-Csv (Join-Path $dir "process-samples.csv") -NoTypeInformation
   $row|ConvertTo-Json -Depth 4
  }
 }
} finally{$env:LOCALAPPDATA=$oldEnv}
$rows|ConvertTo-Json -Depth 5|Set-Content -Encoding utf8 (Join-Path $work "report.json")
if(@($rows|Where-Object {$_.ExitStatus -ne 0 -or !$_.Benchmark}).Count -gt 0){throw "One or more benchmark runs failed; see report"}
