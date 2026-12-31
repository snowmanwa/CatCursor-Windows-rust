[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$CandidateExe,[Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
$CandidateExe=(Resolve-Path $CandidateExe).Path
$OutDir=[IO.Path]::GetFullPath($OutDir)
if(Test-Path $OutDir){throw 'refusing to reuse benchmark update-isolation directory'}
New-Item -ItemType Directory -Path $OutDir|Out-Null
$priorAppdata=$env:LOCALAPPDATA
try {
 $env:LOCALAPPDATA="$OutDir/localappdata"
 $profile="$env:LOCALAPPDATA/CatCursorPure";New-Item -ItemType Directory -Path $profile -Force|Out-Null
 # Persist an explicitly enabled real preference in an isolated profile before
 # launching the actual --benchmark executable. It must bypass this setting.
 @('black','78','1','fps=60','sounds=0','opacity=100','pointer=1','baked=0','updates=1','updates_schema=1','language=en','rate=60','autoquiet=0')|Set-Content -Encoding ascii "$profile/preferences.txt"
 # Older, due state, no valid success. A due worker must update this before making a request.
 @('CCUPDATE1','last_ok=0','attempted=1')|Set-Content -Encoding ascii "$profile/update-state-v1.txt"
 function Snapshot {
  return @(Get-ChildItem -LiteralPath $profile -File -Recurse | Sort-Object FullName | ForEach-Object {
    [ordered]@{name=$_.FullName.Substring($profile.Length);size=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant();mtime=$_.LastWriteTimeUtc.Ticks}
  })
 }
 $before=Snapshot|ConvertTo-Json -Depth 5 -Compress
 $p=Start-Process -FilePath $CandidateExe -WorkingDirectory $OutDir -ArgumentList '--benchmark' -PassThru
 try{if(!$p.WaitForExit(90000)){throw 'benchmark timed out'};if($p.ExitCode -ne 0 -or !(Test-Path "$OutDir/benchmark.txt")){throw "benchmark failed ($($p.ExitCode))"}}
 finally{if(!$p.HasExited){Stop-Process -Id $p.Id -Force}}
 $after=Snapshot|ConvertTo-Json -Depth 5 -Compress
 $ok=$before -eq $after
 [ordered]@{exe_sha256=(Get-FileHash $CandidateExe -Algorithm SHA256).Hash.ToLowerInvariant();persisted_updates_enabled=$true;due_update_state_before=$true;profile_untouched=$ok;before=($before|ConvertFrom-Json);after=($after|ConvertFrom-Json);scope='Actual benchmark invocation and filesystem isolation; unit tests separately verify no fetch callback while disabled. This is not a packet capture.'}|ConvertTo-Json -Depth 6|Set-Content -Encoding utf8 "$OutDir/update-isolation.json"
 if(!$ok){throw 'benchmark changed update/preferences profile state'}
} finally {$env:LOCALAPPDATA=$priorAppdata}
