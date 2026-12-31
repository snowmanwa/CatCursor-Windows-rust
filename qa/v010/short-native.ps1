[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$Exe,[Parameter(Mandatory=$true)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$ExpectedSha256,[Parameter(Mandatory=$true)][string]$OutDir,[switch]$LegacyV081)
$ErrorActionPreference='Stop'
$root=[IO.Path]::GetFullPath($OutDir);if(Test-Path -LiteralPath $root){throw 'Fresh profile output required'};New-Item -ItemType Directory -Path $root|Out-Null
$h=Join-Path $PSScriptRoot 'profile-perf-app.ps1'
foreach($phase in @('active60','idle','baked-warm','normal-cold')){
 $cold=$phase -eq 'normal-cold'
 $coat=if($cold){14}else{0};$size=if($cold){55}else{78}
 & $h -Exe $Exe -ExpectedSha256 $ExpectedSha256 -OutDir (Join-Path $root $phase) -ControlledPhase $phase -Coat $coat -Size $size -LegacyV081:$LegacyV081 -WaitColdProfile:$cold
}
& python (Join-Path $PSScriptRoot 'profile-report.py') --root $root
if($LASTEXITCODE -ne 0){throw 'Profile evidence incomplete'}
