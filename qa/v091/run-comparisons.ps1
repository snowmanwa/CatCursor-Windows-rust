[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$DesktopProof,[Parameter(Mandatory=$true)][string]$OutDir,[switch]$Short,[string]$ExpectedSourceCommit='')
$ErrorActionPreference='Stop'
function AssertExit([string]$step){if($LASTEXITCODE -ne 0){throw "$step exited $LASTEXITCODE"}}
New-Item -Force -ItemType Directory $OutDir|Out-Null;$OutDir=(Resolve-Path $OutDir).Path
$exe=(Get-ChildItem -LiteralPath $DesktopProof -Recurse -Filter 'CatCursor-Rust-v0.9.1-candidate-Windows-x64.exe' | Select-Object -First 1).FullName
$zip=(Get-ChildItem -LiteralPath $DesktopProof -Recurse -Filter 'CatCursor-Rust-v0.9.1-candidate-Windows-x64.zip' | Select-Object -First 1).FullName
$manifest=(Get-ChildItem -LiteralPath $DesktopProof -Recurse -Filter 'build-manifest.json' | Select-Object -First 1).FullName
if(!$exe -or !$zip -or !$manifest){throw 'actual candidate archive unavailable'}
$meta=Get-Content $manifest -Raw | ConvertFrom-Json
$head=(git rev-parse HEAD).Trim()
if(!$ExpectedSourceCommit){$ExpectedSourceCommit=$head}
git merge-base --is-ancestor $ExpectedSourceCommit $head
if($LASTEXITCODE){throw 'candidate source is not an ancestor'}
git diff --exit-code $ExpectedSourceCommit $head -- src assets resources Cargo.toml Cargo.lock build.rs
if($LASTEXITCODE){throw 'candidate product source drift'}
if($meta.source_commit -ne $ExpectedSourceCommit -or $meta.version -ne '0.9.1' -or !$meta.hard_gate_ok){throw 'candidate manifest provenance/asset/size failure'}
if((Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne $meta.exe.sha256 -or (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant() -ne $meta.zip.sha256){throw 'candidate artifact hash mismatch'}
Copy-Item $manifest (Join-Path $OutDir 'candidate-build.json')
& (Join-Path $PSScriptRoot 'fetch-baselines.ps1') -OutDir (Join-Path $OutDir 'baselines')
$old=@{ 'samepack'='583fcce6b989572e03d1e06f0de8b5dd80acd4396f616d3f0fdd27aac72295ca'; 'legacy'='7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e'}
$results=@()
# Independent balanced AB/BA pairs share one runner. Samepack = engine-only delta;
# legacy = prior asset engine delta plus asset change, not an engine-only metric.
foreach($kind in @('samepack','legacy')){
 $v=if($kind -eq 'samepack'){'0.9.0'}else{'0.8.1'}
 $args=@{LegacyExe="$OutDir/baselines/v$v.exe";LegacySha256=$old[$kind];CandidateExe=$exe;CandidateSha256=$meta.exe.sha256;OutDir=(Join-Path $OutDir $kind)}
 if($Short){$args['Short']=$true}
 if($kind -eq 'samepack'){$args['SamePackV090']=$true}
 # Execute a separate PowerShell child to preserve report and run the second
 # baseline even if the first exits nonzero. The invoked script owns safeguards.
 $argv=@('-NoProfile','-File',(Join-Path $PSScriptRoot '../v010/sustained-native.ps1'))
 foreach($key in $args.Keys){$argv+=("-"+$key);if($args[$key] -isnot [bool]){$argv+=$args[$key]}}
 & pwsh @argv
 $results+=@{baseline=$v;sha256=$old[$kind];exit_code=$LASTEXITCODE;report="$kind/sustained.json";scope=if($kind -eq 'samepack'){'same-pack engine-only delta'}else{'engine+upstream asset delta'}}
}
if(!$Short){
 & pwsh -NoProfile -File (Join-Path $PSScriptRoot 'check-samepack-cache.ps1') -BaselineExe "$OutDir/baselines/v0.9.0.exe" -CandidateExe $exe -CandidateSha256 $meta.exe.sha256 -OutDir "$OutDir/samepack-cache"
 $results+=@{baseline='0.9.0';sha256=$old['samepack'];exit_code=$LASTEXITCODE;report='samepack-cache/cross-open.json';scope='same-pack bidirectional persisted cache compatibility'}
}
[ordered]@{source_commit=$meta.source_commit;candidate_sha256=$meta.exe.sha256;pack_sha256='ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f';short_only=[bool]$Short;results=$results;physical_win11_tested=$false}|ConvertTo-Json -Depth 4|Set-Content -Encoding utf8 "$OutDir/comparison-run.json"
if(@($results|Where-Object {$_.exit_code -ne 0}).Count){throw 'one or more actual process comparison gates failed/incomplete; inspect evidence'}
