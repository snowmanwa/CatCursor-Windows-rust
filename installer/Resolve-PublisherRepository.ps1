# Resolve only approved publisher URLs. This is build metadata, NOT an updater
# trust shortcut. Official GitHub.com Actions additionally require the stable
# repository ID, so re-registering the previous name cannot make an official Setup.
param([string]$Requested)
$ErrorActionPreference='Stop'
$old='snowmanwa/CatCursor-Windows-rust'
$new='snowmanwa/ChasePaw'
$allowed=@($old,$new)
if($env:GITHUB_ACTIONS -ceq 'true'){
    $slug=$env:GITHUB_REPOSITORY
    if($env:GITHUB_SERVER_URL -cne 'https://github.com' -or
       $env:GITHUB_REPOSITORY_ID -cne '1516715242' -or
       ($allowed -cnotcontains $slug)){
        throw 'Official Setup requires the approved GitHub.com repository ID and name'
    }
    if($Requested -and $Requested -cne $slug){throw 'Publisher repository does not match actual official CI repository'}
    return $slug
}
# Local builds are not official releases. During the bridge the default is
# still the working old URL; after rename a local builder may explicitly choose
# the approved new URL. Never interpolate arbitrary publisher URLs.
if(-not $Requested){return $old}
if($allowed -cnotcontains $Requested){throw 'Unsupported publisher repository'}
return $Requested
