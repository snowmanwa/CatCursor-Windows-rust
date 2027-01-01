# Isolated publisher resolution matrix; never builds/installs/publishes anything.
# Environment simulations are confined to this test process and restored.
$ErrorActionPreference='Stop'
$script=Join-Path $PSScriptRoot 'Resolve-PublisherRepository.ps1'
$old='snowmanwa/CatCursor-Windows-rust'
$new='snowmanwa/ChasePaw'
$id='1516715242'
$names=@('GITHUB_ACTIONS','GITHUB_SERVER_URL','GITHUB_REPOSITORY_ID','GITHUB_REPOSITORY')
$saved=@{};foreach($n in $names){$saved[$n]=[Environment]::GetEnvironmentVariable($n,'Process')}
$checked=0
function Expect([string]$Actual,[string]$Want) {
    if($Actual -cne $Want){throw "Publisher resolver mismatch: expected $Want; got $Actual"}
    $script:checked++
}
function Reject([scriptblock]$Action){
    $rejected=$false
    try{& $Action|Out-Null}catch{$rejected=$true}
    if(-not $rejected){throw 'Unsupported repository context was accepted'}
    $script:checked++
}
try{
    foreach($n in $names){[Environment]::SetEnvironmentVariable($n,$null,'Process')}
    Expect (& $script) $old
    Expect (& $script -Requested $old) $old
    Expect (& $script -Requested $new) $new
    Reject {& $script -Requested 'other/ChasePaw'}
    Reject {& $script -Requested 'snowmanwa/ChasePaw?x=1'}
    $env:GITHUB_ACTIONS='true';$env:GITHUB_SERVER_URL='https://github.com';$env:GITHUB_REPOSITORY_ID=$id
    foreach($slug in @($old,$new)){
        $env:GITHUB_REPOSITORY=$slug
        Expect (& $script) $slug
        Expect (& $script -Requested $slug) $slug
        $other=if($slug -ceq $old){$new}else{$old}
        Reject {& $script -Requested $other}
        $env:GITHUB_REPOSITORY_ID='1516715243'
        Reject {& $script}
        $env:GITHUB_REPOSITORY_ID=$id
        $env:GITHUB_SERVER_URL='https://github.com.attacker.invalid'
        Reject {& $script}
        $env:GITHUB_SERVER_URL='https://github.com'
    }
    foreach($slug in @('other/ChasePaw','snowmanwa/NotChasePaw','snowmanwa/ChasePaw/extra')){
        $env:GITHUB_REPOSITORY=$slug;Reject {& $script}
    }
    Write-Host "Publisher repository resolver: $checked checks passed; old/new official ID and local explicit URLs isolated."
}finally{foreach($n in $names){[Environment]::SetEnvironmentVariable($n,$saved[$n],'Process')}}
