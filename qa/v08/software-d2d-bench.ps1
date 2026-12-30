[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$DefaultExe,[Parameter(Mandatory=$true)][string]$SoftwareExe,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
$exes=@{default=(Resolve-Path $DefaultExe).Path;software=(Resolve-Path $SoftwareExe).Path}
$out=[IO.Path]::GetFullPath($OutDir)
New-Item -ItemType Directory $out | Out-Null
$original=$env:LOCALAPPDATA
$summary=[Collections.Generic.List[object]]::new()
# AB BA AB balanced runs, each in a brand-new isolated working/config directory.
foreach($mode in @('--benchmark','--benchmark-idle')){
  $n=0
  foreach($variant in @('default','software','software','default','default','software')){
    $n++
    $label="$($mode.TrimStart('-'))-$n-$variant"
    $dir=Join-Path $out $label
    $data=Join-Path $dir 'appdata'
    New-Item -ItemType Directory $data -Force | Out-Null
    $env:LOCALAPPDATA=$data
    $s=[Diagnostics.Stopwatch]::StartNew()
    $p=$null;$rows=[Collections.Generic.List[object]]::new()
    try{
      $p=Start-Process $exes[$variant] -WorkingDirectory $dir -ArgumentList $mode -PassThru
      while(!$p.HasExited -and $s.Elapsed.TotalSeconds -lt 40){
        try{
          $p.Refresh()
          if(!$p.HasExited){
            $rows.Add([pscustomobject]@{time=$s.Elapsed.TotalSeconds;private_mib=$p.PrivateMemorySize64/1MB;working_mib=$p.WorkingSet64/1MB;cpu_seconds=$p.TotalProcessorTime.TotalSeconds;threads=$p.Threads.Count;handles=$p.HandleCount})
          }
        }catch{if(!$p.HasExited){throw}}
        Start-Sleep -Milliseconds 200
      }
      if(!$p.HasExited){throw 'benchmark timeout'}
      if($p.ExitCode -ne 0){throw "benchmark exit $($p.ExitCode)"}
      $report=Get-Content -Raw (Join-Path $dir 'benchmark.txt')
      if($report -notmatch 'seconds\s+([0-9.]+)\s+frames\s+([0-9]+)\s+fps\s+([0-9.]+)'){throw "benchmark metadata absent"}
      $duration=[double]$Matches[1];$frames=[int]$Matches[2];$fps=[double]$Matches[3]
      if($frames -le 0){throw "zero frames"}
      $active=@($rows.ToArray()|Where-Object {$_.time -ge 2})
      if($active.Count -lt 2){throw "insufficient memory/CPU records"}
      $wall=$active[-1].time-$active[0].time
      $cpu=100*($active[-1].cpu_seconds-$active[0].cpu_seconds)/$wall
      $record=[pscustomobject]@{mode=$mode;variant=$variant;trial=$n;sample_count=$active.Count;exe_sha256=(Get-FileHash $exes[$variant]).Hash;seconds=$duration;frames=$frames;fps=$fps;cpu_one_core_pct=$cpu;private_mean_mib=($active|Measure-Object private_mib -Average).Average;private_peak_mib=($active|Measure-Object private_mib -Maximum).Maximum;working_mean_mib=($active|Measure-Object working_mib -Average).Average}
      $summary.Add($record);$record|ConvertTo-Json -Compress
      $rows.ToArray()|Export-Csv (Join-Path $dir 'samples.csv') -NoTypeInformation
    }finally{
      if($p -and !$p.HasExited){Stop-Process -Id $p.Id -Force}
      $env:LOCALAPPDATA=$original
    }
  }
}
$summary.ToArray()|Export-Csv (Join-Path $out 'summary.csv') -NoTypeInformation
$summary.ToArray()|ConvertTo-Json -Depth 4|Set-Content -Encoding utf8 (Join-Path $out 'summary.json')
