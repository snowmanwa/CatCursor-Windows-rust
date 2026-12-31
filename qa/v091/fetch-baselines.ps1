[CmdletBinding()]
param([string]$OutDir='baseline-binaries')
$ErrorActionPreference='Stop';New-Item -Force -ItemType Directory $OutDir|Out-Null
$items=@(
 @{version='0.9.0';sha='583fcce6b989572e03d1e06f0de8b5dd80acd4396f616d3f0fdd27aac72295ca'},
 @{version='0.8.1';sha='7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e'}
)
foreach($i in $items){
 $url="https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v$($i.version)/CatCursor-Rust-v$($i.version)-Windows-x64.exe"
 $dest=Join-Path $OutDir ("v"+$i.version+".exe")
 Invoke-WebRequest $url -OutFile $dest
 if((Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLowerInvariant() -ne $i.sha){throw "Published baseline SHA mismatch $($i.version)"}
 $i['path']=(Resolve-Path $dest).Path;$i['url']=$url
}
$items|ConvertTo-Json -Depth 3|Set-Content -Encoding utf8 (Join-Path $OutDir 'baselines.json')
