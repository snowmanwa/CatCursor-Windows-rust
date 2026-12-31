[CmdletBinding()]
param([int]$Shard=0,[int]$ShardCount=8,[int]$Jobs=2,[string]$OutDir='v09-strict')
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$root=$PWD.Path;$OutDir=[IO.Path]::GetFullPath($OutDir)
if($Shard -lt 0 -or $Shard -ge $ShardCount -or $ShardCount -le 0){throw 'invalid strict shard'}
New-Item -ItemType Directory -Force $OutDir|Out-Null
$oldDir=Join-Path $OutDir 'native-old';$newDir=Join-Path $OutDir 'native-new'
& (Join-Path $PSScriptRoot '../v182/build-native.ps1') -Upstream (Join-Path $OutDir 'upstream-old') -OutDir $oldDir
& (Join-Path $PSScriptRoot 'build-native-v19.ps1') -Upstream (Join-Path $OutDir 'upstream-v19') -OutDir $newDir
$manifest=Join-Path $OutDir 'golden-v182-inputs-3630.csv'
& python (Join-Path $PSScriptRoot '../v182/generate-manifest.py') --legacy (Join-Path $root 'qa/v16/golden108.csv') --metadata (Join-Path $oldDir 'clip-metadata.csv') --out $manifest
if($LASTEXITCODE -ne 0){throw 'historical input manifest generation failed'}
$length=@(Import-Csv $manifest).Count;if($length -ne 3630){throw "historical manifest count drifted: $length"}
$count=[int][Math]::Ceiling($length/[double]$ShardCount);$start=$Shard*$count;$count=[int][Math]::Min($count,$length-$start)
if($count -le 0){throw 'empty shard'}
$src=Join-Path $PSScriptRoot 'production_live_truth.rs';$example=Join-Path $root 'examples/v09_production_truth.rs'
if(Test-Path $example){if((Get-FileHash $example).Hash -ne (Get-FileHash $src).Hash){throw 'existing truth example differs'}}else{Copy-Item $src $example}
$env:RUSTFLAGS='-C target-feature=+crt-static';$env:CARGO_TARGET_DIR=Join-Path $OutDir 'rust-target'
& cargo build --locked --release --target x86_64-pc-windows-msvc --example v09_production_truth
if($LASTEXITCODE -ne 0){throw 'actual candidate truth probe compile failed'}
& rustc -vV|Set-Content -Encoding utf8 (Join-Path $OutDir 'rust-build-info.txt')
& python (Join-Path $PSScriptRoot 'compare-three.py') --manifest $manifest --old (Join-Path $oldDir 'native_truth.exe') --new (Join-Path $newDir 'native_v19_truth.exe') --rust (Join-Path $env:CARGO_TARGET_DIR 'x86_64-pc-windows-msvc/release/examples/v09_production_truth.exe') --old-info (Join-Path $oldDir 'native-build.json') --new-info (Join-Path $newDir 'native-build-v19.json') --out (Join-Path $OutDir 'comparison') --jobs $Jobs --start $start --count $count
if($LASTEXITCODE -ne 0){throw 'new v1.9 strict production comparison failed/incomplete; inspect actual report files'}
