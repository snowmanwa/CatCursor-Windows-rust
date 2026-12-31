[CmdletBinding()]
param([Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-f]{40}$')][string]$FrozenSource,
      [Parameter(Mandatory=$true)][ValidateSet('x64','arm64')][string]$Arch,
      [Parameter(Mandatory=$true)][string]$Destination,
      [Parameter(Mandatory=$true)][string]$Evidence)
$ErrorActionPreference='Stop'
if(!$env:GITHUB_REPOSITORY -or $env:GITHUB_ACTIONS -ne 'true'){throw 'CI artifact identity required'}
$repo=$env:GITHUB_REPOSITORY
# Only a completed, successful build workflow at the exact source commit
# can supply the bytes. Never choose a latest artifact on another commit.
$raw=& gh api --method GET "repos/$repo/actions/workflows/chasepaw-candidate.yml/runs" -f head_sha=$FrozenSource -f event=push -f per_page=100
if($LASTEXITCODE -ne 0){throw 'exact-source candidate workflow lookup failed; cannot prove published-candidate-byte identity'}
$runs=@(($raw|ConvertFrom-Json).workflow_runs|Where-Object {
 $_.head_sha -eq $FrozenSource -and $_.head_branch -eq 'candidate/chasepaw-v1.0.1' -and $_.status -eq 'completed' -and $_.conclusion -eq 'success'
})
if($runs.Count -ne 1){throw "expected exactly one successful frozen candidate build; found $($runs.Count)"}
$run=$runs[0]
$name="chasepaw-native-$Arch"
$raw=& gh api "repos/$repo/actions/runs/$($run.id)/artifacts?per_page=100"
if($LASTEXITCODE -ne 0){throw 'artifact identity lookup failed'}
$found=@(($raw|ConvertFrom-Json).artifacts|Where-Object {$_.name -eq $name -and !$_.expired})
if($found.Count -ne 1){throw 'candidate artifact absent or ambiguous'}
$download=Join-Path $env:RUNNER_TEMP "v101-exact-source-$Arch"
if(Test-Path $download){throw 'fresh artifact download directory required'}
New-Item -ItemType Directory $download|Out-Null
& gh run download $run.id --repo $repo --name $name --dir $download
if($LASTEXITCODE -ne 0){throw 'exact-source candidate artifact download failed'}
$proofs=@(Get-ChildItem -LiteralPath $download -Recurse -File -Filter build-proof.json)
$exes=@(Get-ChildItem -LiteralPath $download -Recurse -File -Filter CatCursorRust.exe)
if($proofs.Count -ne 1 -or $exes.Count -ne 1){throw 'candidate artifact file set invalid'}
$proof=Get-Content -Raw -LiteralPath $proofs[0].FullName|ConvertFrom-Json
$actual=(Get-FileHash -LiteralPath $exes[0].FullName -Algorithm SHA256).Hash.ToLowerInvariant()
if($proof.source_commit -ne $FrozenSource -or $proof.architecture -ne $Arch -or $proof.version -ne '1.0.1' -or
   $proof.exe.sha256 -ne $actual -or [long]$proof.exe.bytes -ne $exes[0].Length -or ([int]$proof.native_tests_passed -le 0) -or $proof.startup_bench -ne 'passed' -or $proof.dynamic_msvc_runtime -ne $false -or $proof.runner_temp_unset_init -ne 'passed' -or $proof.exe.name -ne 'CatCursorRust.exe' -or $proof.pe_machine -ne $(if($Arch -eq 'arm64'){'0xaa64'}else{'0x8664'})){
 throw 'candidate artifact build-proof source/arch/test/byte mismatch'
}
$v=$exes[0].VersionInfo
if($v.ProductVersion -ne '1.0.1' -or $v.FileVersion -ne '1.0.1'){throw 'artifact version metadata mismatch'}
Copy-Item -LiteralPath $exes[0].FullName -Destination $Destination
if((Get-FileHash $Destination -Algorithm SHA256).Hash.ToLowerInvariant() -ne $actual){throw 'candidate copy changed bytes'}
Copy-Item -LiteralPath $proofs[0].FullName -Destination (Join-Path $Evidence 'candidate-build-proof.json')
[ordered]@{source_commit=$FrozenSource;architecture=$Arch;workflow_run_id=$run.id;workflow_url=$run.html_url;artifact_id=$found[0].id;artifact_digest=$found[0].digest;artifact_name=$name;exe_sha256=$actual;exe_bytes=$exes[0].Length;performance_executable_scope='exact independently verified candidate packaging bytes, not rebuild';physical_win11_tested=$false}|ConvertTo-Json -Depth 5|Set-Content (Join-Path $Evidence 'candidate-artifact-provenance.json')
