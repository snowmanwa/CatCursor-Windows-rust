param([Parameter(Mandatory)][string]$Directory)
$ErrorActionPreference='Stop'
function Sha([string]$Name){(Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $Directory $Name)).Hash.ToLowerInvariant()}
$rows=foreach($row in (Import-Csv (Join-Path $Directory 'hotspots.csv'))){
 $stem=$row.file_base
 $kind=$row.kind
 $icon=$stem -replace ('-'+$kind+'-frame[0-9]+$'),('.'+$kind)
 $record=[ordered]@{}
 foreach($p in $row.PSObject.Properties){$record[$p.Name]=$p.Value}
 $record['cursor_file_sha256']=Sha $icon
 $record['source_bgra_sha256']=Sha ($stem+'-source.bgra')
 $record['native_light_bgra_sha256']=Sha ($stem+'-light.bgra')
 $record['native_dark_bgra_sha256']=Sha ($stem+'-dark.bgra')
 [pscustomobject]$record
}
$rows|Export-Csv -NoTypeInformation -Encoding UTF8 (Join-Path $Directory 'hotspots-sha256.csv')
Get-ChildItem -LiteralPath $Directory -File|Sort-Object Name|ForEach-Object {"$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant())  $($_.Name)"}|Set-Content -Encoding ASCII (Join-Path $Directory 'SHA256SUMS.txt')
