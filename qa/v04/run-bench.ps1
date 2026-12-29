param([Parameter(Mandatory=$true)][string]$Exe,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
$exe=(Resolve-Path -LiteralPath $Exe).Path
if(Test-Path -LiteralPath $OutDir){throw 'Use exclusive benchmark output'}
New-Item -ItemType Directory $OutDir|Out-Null
$rows=@()
$old=$env:LOCALAPPDATA
try{
 foreach($mode in @('--benchmark','--benchmark-fps30','--benchmark-auto','--benchmark-idle')){
  $dir=Join-Path $OutDir ($mode.TrimStart('-'));New-Item -ItemType Directory $dir|Out-Null
  $env:LOCALAPPDATA=Join-Path $dir 'isolated-appdata';New-Item -ItemType Directory $env:LOCALAPPDATA|Out-Null
  # Only the production benchmark entry points are launched (no normal cursor/registry operation).
  $p=Start-Process -FilePath $exe -ArgumentList $mode -WorkingDirectory $dir -PassThru
  if(!$p.WaitForExit(120000)){$p.Kill();$p.WaitForExit();$status='timeout'}else{$status=$p.ExitCode}
  $f=Join-Path $dir 'benchmark.txt';$raw=if(Test-Path $f){Get-Content -LiteralPath $f -Raw}else{''}
  $frame=[regex]::Match($raw,'frames\s+(\d+)\s+fps\s+([\d.]+)\s+minimum_interval_ms\s+([\d.]+)')
  $idle=[regex]::Match($raw,'sleep_frames\s+(\d+)')
  $fps=if($frame.Success){[double]::Parse($frame.Groups[2].Value,[Globalization.CultureInfo]::InvariantCulture)}else{0}
  $min=if($frame.Success){[double]::Parse($frame.Groups[3].Value,[Globalization.CultureInfo]::InvariantCulture)}else{0}
  $frames=if($frame.Success){[int]$frame.Groups[1].Value}else{0}
  $ok=$status -eq 0 -and $frames -gt 0 -and $min -gt 0
  # Slot-based pacing may have a short interval after a late frame; report the actual
  # minimum rather than falsely requiring each interval to equal the average cap.
  if($mode -eq '--benchmark'){$ok=$ok -and $fps -le 61.5}
  if($mode -eq '--benchmark-fps30'){$ok=$ok -and $fps -le 31.5}
  if($mode -eq '--benchmark-auto'){$ok=$ok -and $fps -le 121.5}
  if($mode -eq '--benchmark-idle'){$ok=$ok -and $idle.Success -and [int]$idle.Groups[1].Value -eq 0}
  $rows += [pscustomobject]@{mode=$mode;exit=$status;frames=$frames;fps=$fps;minimum_interval_ms=$min;raw=$raw;ok=$ok}
 }
}finally{$env:LOCALAPPDATA=$old}
$rows|ConvertTo-Json -Depth 4|Set-Content -Encoding utf8 (Join-Path $OutDir 'report.json')
$rows|Format-Table mode,exit,frames,fps,minimum_interval_ms,ok
if(@($rows|Where-Object{!$_.ok}).Count -gt 0){throw 'One or more actual pacing/sleep regressions failed'}
