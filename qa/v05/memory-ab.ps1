[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$Baseline,[Parameter(Mandatory=$true)][string]$Candidate,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
$Baseline=(Resolve-Path $Baseline).Path;$Candidate=(Resolve-Path $Candidate).Path
$out=[IO.Path]::GetFullPath($OutDir);if(Test-Path $out){throw "Output exists"};New-Item -ItemType Directory $out|Out-Null
$all=[Collections.Generic.List[object]]::new()
$summaries=[Collections.Generic.List[object]]::new()
$old=$env:LOCALAPPDATA
function Stats($rows,$field){
 $v=@($rows|ForEach-Object{[double]$_.$field}|Sort-Object)
 if(!$v.Count){return $null}
 [ordered]@{min=$v[0];mean=($v|Measure-Object -Average).Average;p50=$v[[int][Math]::Floor(($v.Count-1)*0.5)];p95=$v[[int][Math]::Floor(($v.Count-1)*0.95)];max=$v[-1];last=$rows[-1].$field}
}
function Measure-Run($version,$exe,$scenario,$arg,$seconds,$normal){
 $dir=Join-Path $out "$version-$scenario";New-Item -ItemType Directory $dir|Out-Null
 $env:LOCALAPPDATA=Join-Path $dir 'appdata'
 New-Item -ItemType Directory "$env:LOCALAPPDATA/CatCursorPure" -Force|Out-Null
 if($normal){
  # Explicitly keep system pointer, do not activate auto-start, updates or registry changes.
  @("black","78","1","fps=60","sounds=1","opacity=100","pointer=1","baked=0","updates=0","updates_schema=1","language=en","rate=60","autoquiet=0")|Set-Content -Encoding ascii "$env:LOCALAPPDATA/CatCursorPure/preferences.txt"
 }
 $sw=[Diagnostics.Stopwatch]::StartNew()
 $sp=@{FilePath=$exe;WorkingDirectory=$dir;PassThru=$true}
 if($arg){$sp.ArgumentList=$arg}
 $p=Start-Process @sp
 $r=[Collections.Generic.List[object]]::new()
 try{
  while($sw.Elapsed.TotalSeconds -lt $seconds){
   $p.Refresh()
   if($p.HasExited){break}
   $v=Get-Process -Id $p.Id -ErrorAction SilentlyContinue
   if($v){
    $sample=[pscustomobject]@{version=$version;scenario=$scenario;seconds=[Math]::Round($sw.Elapsed.TotalSeconds,3);private_mib=[Math]::Round($v.PrivateMemorySize64/1MB,3);working_mib=[Math]::Round($v.WorkingSet64/1MB,3);cpu_s=[Math]::Round($v.TotalProcessorTime.TotalSeconds,4);threads=$v.Threads.Count;handles=$v.HandleCount}
    $r.Add($sample);$all.Add($sample)
   }
   Start-Sleep -Milliseconds 250
  }
  $p.Refresh()
  if(!$normal){
   if(!$p.HasExited){if(!$p.WaitForExit(5000)){throw "$version/$scenario timed out"}}
   if($p.ExitCode -ne 0){throw "$version/$scenario exit $($p.ExitCode)"}
   if(!(Test-Path "$dir/benchmark.txt")){throw "$version/$scenario missing benchmark output"}
  }elseif($p.HasExited){throw "$version/$scenario unexpectedly exited"}
 }finally{if(!$p.HasExited){Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue;try{$p.WaitForExit(3000)|Out-Null}catch{}}}
 if($r.Count -lt 3){throw "Not enough measurements $version/$scenario"}
 $r.ToArray()|Export-Csv "$dir/samples.csv" -NoTypeInformation
 $settled=@($r.ToArray()|Where-Object{$_.seconds -ge 2});if($settled.Count -eq 0){$settled=$r.ToArray()}
 $sleep=@();if($scenario -eq 'idle'){$sleep=@($r.ToArray()|Where-Object{$_.seconds -ge 10 -and $_.seconds -lt 17.5})};if($normal){$sleep=@($r.ToArray()|Where-Object{$_.seconds -ge 20})}
 $s=[ordered]@{version=$version;scenario=$scenario;samples=$r.Count;exe_sha256=(Get-FileHash $exe -Algorithm SHA256).Hash.ToLower();private_mib_all=(Stats ($r.ToArray()) 'private_mib');private_mib_after_start=(Stats $settled 'private_mib');working_mib_all=(Stats ($r.ToArray()) 'working_mib');private_mib_idle=(Stats $sleep 'private_mib');last_cpu_s=$r[-1].cpu_s;last_handles=$r[-1].handles;last_threads=$r[-1].threads;benchmark=if(Test-Path "$dir/benchmark.txt"){Get-Content "$dir/benchmark.txt" -Raw}else{$null}}
 $summaries.Add([pscustomobject]$s)
 $s|ConvertTo-Json -Depth 6|Tee-Object -FilePath "$dir/summary.json"
}
try{
 foreach($pair in @(@('v0.4.0',$Baseline),@('candidate',$Candidate))){
  Measure-Run $pair[0] $pair[1] 'active60' '--benchmark' 13 $false
  Measure-Run $pair[0] $pair[1] 'idle' '--benchmark-idle' 23 $false
  Measure-Run $pair[0] $pair[1] 'baked' '--benchmark-baked' 13 $false
  Measure-Run $pair[0] $pair[1] 'normal' '' 40 $true
 }
}finally{
 $env:LOCALAPPDATA=$old
 $all.ToArray()|Export-Csv "$out/all-samples.csv" -NoTypeInformation
 $summaries.ToArray()|ConvertTo-Json -Depth 7|Set-Content -Encoding utf8 "$out/summary.json"
}
$summary=$summaries.ToArray()
$summary|ForEach-Object{[pscustomobject]@{version=$_.version;scenario=$_.scenario;private_mean_mib=[Math]::Round($_.private_mib_after_start.mean,2);private_peak_mib=$_.private_mib_all.max;idle_mean_mib=if($_.private_mib_idle){[Math]::Round($_.private_mib_idle.mean,2)}else{$null};working_peak_mib=$_.working_mib_all.max}}|Format-Table -AutoSize
