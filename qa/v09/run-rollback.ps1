[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$OutDir)
$ErrorActionPreference='Stop'
$root=$PWD.Path;$OutDir=[IO.Path]::GetFullPath($OutDir);$old=Join-Path $OutDir 'old-v081'
$pin='f277698dc63fbe0fdcb17a89e93aacb1cb5d4aa3'
function Checked([string]$label){if($LASTEXITCODE -ne 0){throw "$label exited $LASTEXITCODE"}}
& git init --quiet $old;Checked 'git init old'
& git -C $old remote add origin 'https://github.com/snowmanwa/CatCursor-Windows-rust.git';Checked 'remote old'
& git -C $old fetch --depth=1 origin $pin;Checked 'fetch old pinned source'
& git -C $old checkout --detach $pin;Checked 'checkout old source'
if((git -C $old rev-parse HEAD).Trim() -ne $pin){throw 'old source pin mismatch'}
$src=Join-Path $PSScriptRoot 'rollback_probe.rs'
Copy-Item $src (Join-Path $old 'examples/v09_rollback_probe.rs')
$candidateExample=Join-Path $root 'examples/v09_rollback_probe.rs'
$sourceText=Get-Content -Raw $src
$sourceText=$sourceText.Replace('// M2_MODULE_INSERT','#[path="../src/m2/mod.rs"]mod m2;').Replace('// M2_INITIALIZE_INSERT','{let p=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&p).expect("pack runtime index");}')
Set-Content -Encoding utf8NoBOM $candidateExample $sourceText
Push-Location $old
try{cargo build --locked --release --target x86_64-pc-windows-msvc --example v09_rollback_probe 2>&1|Tee-Object "$OutDir/old-cargo-build.log";Checked 'old real cache probe build'}finally{Pop-Location}
cargo build --locked --release --target x86_64-pc-windows-msvc --example v09_rollback_probe 2>&1|Tee-Object "$OutDir/new-cargo-build.log";Checked 'candidate real cache probe build'
$oldProbe=Join-Path $old 'target/x86_64-pc-windows-msvc/release/examples/v09_rollback_probe.exe';$newProbe=Join-Path $root 'target/x86_64-pc-windows-msvc/release/examples/v09_rollback_probe.exe'
$env:LOCALAPPDATA="$OutDir/localappdata";New-Item -ItemType Directory -Force $env:LOCALAPPDATA|Out-Null
& $oldProbe seed-old "$OutDir/old-seed.crop" 2>&1|Tee-Object "$OutDir/seed.log";Checked 'old actual v8 seed'
$oldCache=Get-ChildItem "$env:LOCALAPPDATA/CatCursorPure/frame-cache-v8" -Recurse -File
if(!$oldCache){throw 'old actual cache not produced'}
function Snapshot-Old(){return @(Get-ChildItem "$env:LOCALAPPDATA/CatCursorPure/frame-cache-v8" -Recurse -File|Sort-Object FullName|ForEach-Object {[ordered]@{name=$_.Name;bytes=$_.Length;sha256=(Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant();mtime=$_.LastWriteTimeUtc.ToString('O')}})}
$before=Snapshot-Old|ConvertTo-Json -Depth 4 -Compress
& $newProbe candidate "$OutDir/candidate.crop" 2>&1|Tee-Object "$OutDir/candidate.log";Checked 'candidate fresh v9 cache + compatible settings'
$after=Snapshot-Old|ConvertTo-Json -Depth 4 -Compress;if($before -ne $after){throw 'candidate changed old v8 bytes, paths, or mtimes'}
$ns='frame-cache-v9-ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
if(!(Get-ChildItem "$env:LOCALAPPDATA/CatCursorPure/$ns" -Filter '*.ccrp')){throw 'candidate separate hash-namespaced v9 cache missing'}
& $oldProbe rollback-old "$OutDir/old-rollback.crop" 2>&1|Tee-Object "$OutDir/rollback.log";Checked 'old source rollback warm cache and new setting'
$restored=(Get-FileHash "$OutDir/old-rollback.crop" -Algorithm SHA256).Hash.ToLowerInvariant();$seed=(Get-FileHash "$OutDir/old-seed.crop" -Algorithm SHA256).Hash.ToLowerInvariant()
if($restored -ne $seed){throw 'old rollback crop changed'}
if((Snapshot-Old|ConvertTo-Json -Depth 4 -Compress) -ne $before){throw 'rollback rewrote old cache unexpectedly'}
# Also execute the actual already-published v0.8.1 binary after migration.
# The built-in benchmark intentionally bypasses settings; old probe above
# validates actual production Settings + FrameCache (not a GUI workflow).
$prior="$OutDir/v081-official.exe"
Invoke-WebRequest -Uri 'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.exe' -OutFile $prior
$sha=(Get-FileHash $prior -Algorithm SHA256).Hash.ToLowerInvariant();if($sha -ne '7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e'){throw 'prior public binary hash mismatch'}
$benchmarkDir="$OutDir/old-exe-bench";New-Item -ItemType Directory -Force $benchmarkDir|Out-Null
$p=Start-Process $prior -ArgumentList '--benchmark' -WorkingDirectory $benchmarkDir -PassThru
try{if(!$p.WaitForExit(90000)){throw 'rollback executable timeout'};if($p.ExitCode -ne 0 -or !(Test-Path "$benchmarkDir/benchmark.txt")){throw 'actual prior release executable benchmark failed'}}finally{if(!$p.HasExited){Stop-Process $p.Id -Force}}
[ordered]@{ok=$true;old_source=$pin;old_official_release_sha256=$sha;old_cache_snapshot=($before|ConvertFrom-Json);old_cache_preserved=$true;v09_cache_namespace=$ns;old_seed_crop_sha256=$seed;old_rollback_crop_sha256=$restored;old_reopened_warm=$true;settings_compatible=$true;released_v081_executable_smoke=$true;scope='Isolated native production settings/cache modules + prior real executable benchmark; not physical desktop GUI rollback.'}|ConvertTo-Json -Depth 6|Set-Content -Encoding utf8 "$OutDir/rollback-proof.json"
