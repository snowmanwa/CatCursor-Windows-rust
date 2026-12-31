[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('x64','arm64')][string]$Arch,
 [Parameter(Mandatory)][string]$Setup,
 [Parameter(Mandatory)][string]$Exe,
 [Parameter(Mandatory)][string]$WrongArchSetup,
 [Parameter(Mandatory)][string]$OutDir,
 [Parameter(Mandatory)][string]$ThirdPartyLicenses,
 [Parameter(Mandatory)][string]$SourceCommit,
 [string]$OldAssetDir,
 [string]$OldCacheProbe,
 [string]$NewCacheProbe,
 [string]$OldCacheSourceCommit,
 [string]$NewCacheSourceCommit,
 [ValidateRange(30,600)][int]$CacheTimeoutSeconds=240
)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted'){throw 'Upgrade QA requires a disposable GitHub-hosted Windows runner'}
$wantArch=if($Arch -eq 'arm64'){'Arm64'}else{'X64'}
if([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne $wantArch){throw 'Wrong native Windows architecture'}
foreach($k in @('Setup','Exe','WrongArchSetup','ThirdPartyLicenses')){Set-Variable -Name $k -Value (Resolve-Path -LiteralPath (Get-Variable -Name $k -ValueOnly)).Path}
$reportDir=Join-Path ([IO.Path]::GetFullPath($OutDir)) 'upgrade-v095-v100'
if(Test-Path -LiteralPath $reportDir){throw 'Upgrade report directory already exists'}
New-Item -ItemType Directory -Force $reportDir|Out-Null
$qa=Join-Path ([IO.Path]::GetTempPath()) ('chasepaw-upgrade-qa-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $qa|Out-Null
function Check([bool]$ok,[string]$why){if(-not $ok){throw $why}}
function Hash([string]$p){return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant()}
function SamePath([string]$a,[string]$b){return [string]::Equals([IO.Path]::GetFullPath($a).TrimEnd([char]92),[IO.Path]::GetFullPath($b).TrimEnd([char]92),[StringComparison]::OrdinalIgnoreCase)}
function Machine([string]$p){$r=[IO.BinaryReader]::new([IO.File]::OpenRead($p));try{Check ($r.ReadUInt16() -eq 0x5a4d) 'Not MZ';$r.BaseStream.Position=0x3c;$o=$r.ReadUInt32();Check ($o -ge 64 -and $o+26 -le $r.BaseStream.Length) 'Invalid PE offset';$r.BaseStream.Position=$o;Check ($r.ReadUInt32() -eq 0x4550) 'Not PE';$m=$r.ReadUInt16();$r.BaseStream.Position=$o+24;Check ($r.ReadUInt16() -eq 0x20b) 'Not PE32+';return $m}finally{$r.Dispose()}}
$sourceSha=Hash $Exe;$setupSha=Hash $Setup;$wrongSha=Hash $WrongArchSetup;$licenseSha=Hash $ThirdPartyLicenses
$m=@{x64=0x8664;arm64=0xaa64}[$Arch]
Check ((Machine $Exe) -eq $m) 'Candidate payload not native'
$nativeInfo=[Diagnostics.FileVersionInfo]::GetVersionInfo($Exe)
Check ($nativeInfo.ProductName -eq 'CatCursor Rust' -and $nativeInfo.ProductVersion -eq '1.0.0') 'Candidate internal compatibility product/version changed'
$setupInfo=[Diagnostics.FileVersionInfo]::GetVersionInfo($Setup)
$setupMetadata=[ordered]@{ProductName=$setupInfo.ProductName;FileDescription=$setupInfo.FileDescription;ProductVersion=$setupInfo.ProductVersion;FileVersion=$setupInfo.FileVersion;OriginalFilename=$setupInfo.OriginalFilename}
$setupMetadata|ConvertTo-Json|Tee-Object (Join-Path $reportDir 'setup-metadata.json')
$setupProduct=([string]$setupInfo.ProductName).Trim();$setupDescription=([string]$setupInfo.FileDescription).Trim()
Check ($setupProduct -ceq 'ChasePaw' -and $setupDescription -ceq 'ChasePaw Setup') 'Candidate Setup PE brand missing after trimming padding'
Check ((Split-Path $Setup -Leaf) -ceq "ChasePaw-v1.0.0-Windows-$Arch-Setup.exe") 'Candidate brand filename mismatch'
Check ($nativeInfo.FileDescription -ceq 'ChasePaw for Windows') 'Candidate native FileDescription brand mismatch'

# Authenticate the old setup/payload against immutable public v0.9.5 manifest
# and checksum-file byte digests. Optional supplied files still get every check.
$oldBase='https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/'
$oldExeDigest=@{x64='05f8044412c0c5f30f2b1420d14a878b8836ea82e00542fdfdfce54585236b6b';arm64='c1c264a71da910dc0616509b49d09defce841c49e640079f6647a29d3bc9a499'}[$Arch]
$oldSetupSize=@{x64=5366536;arm64=5283092}[$Arch]
$oldExeName="CatCursor-Rust-v0.9.5-Windows-$Arch.exe"
$oldSetupName="CatCursor-Rust-v0.9.5-Windows-$Arch-Setup.exe"
if($OldAssetDir){$oldDir=(Resolve-Path -LiteralPath $OldAssetDir).Path}else{$oldDir=Join-Path $qa 'official-v095';New-Item -ItemType Directory $oldDir|Out-Null}
function Old-File([string]$name){
 $p=Join-Path $oldDir $name
 if(-not $OldAssetDir){Invoke-WebRequest -Uri ($oldBase+$name) -OutFile $p}
 Check (Test-Path -LiteralPath $p -PathType Leaf) ('Official asset missing: '+$name)
 return $p
}
$oldManifest=Old-File 'build-manifest.json'
$oldSums=Old-File 'SHA256SUMS.txt'
Check ((Hash $oldManifest) -eq '4a63195768796c4f3db477e06471170c518fe0d348398fa93faade1b63e0773b') 'Old release manifest digest differs'
Check ((Hash $oldSums) -eq '3970e9494224a097aeeae60e001bf72f780631897331222f5938b3cc29d71ddc') 'Old release checksum file digest differs'
$manifest=Get-Content -LiteralPath $oldManifest -Raw|ConvertFrom-Json
Check ($manifest.version -eq '0.9.5') 'Old manifest version mismatch'
$entry=$manifest.architectures.PSObject.Properties[$Arch].Value
Check ($null -ne $entry -and $entry.exe.name -eq $oldExeName -and $entry.setup.name -eq $oldSetupName -and ([int64]$entry.setup.bytes) -eq $oldSetupSize -and $entry.exe.sha256 -eq $oldExeDigest) 'Old manifest architecture/name/size/EXE pin mismatch'
$sums=Get-Content -LiteralPath $oldSums
function Verify-OldAsset([string]$name,$meta){
 Check ($meta.sha256 -match '^[a-fA-F0-9]{64}$' -and $meta.bytes -gt 0) 'Invalid pinned manifest asset record'
 $p=Old-File $name
 $lines=@($sums|Where-Object{$_ -match ('^\s*([a-fA-F0-9]{64})\s+\*?'+[regex]::Escape($name)+'\s*$')})
 Check ($lines.Count -eq 1) ('Missing/duplicate old checksum entry: '+$name)
 $sum=([regex]::Match($lines[0],'^\s*([a-fA-F0-9]{64})')).Groups[1].Value.ToLowerInvariant()
 Check ($sum -eq $meta.sha256 -and (Hash $p) -eq $sum -and (Get-Item -LiteralPath $p).Length -eq [int64]$meta.bytes) ('Old official asset failed integrity: '+$name)
 return $p
}
$oldExe=Verify-OldAsset $oldExeName $entry.exe
$oldSetup=Verify-OldAsset $oldSetupName $entry.setup
$oldSha=Hash $oldExe;$oldSetupSha=Hash $oldSetup
$useSourceCache=[bool]($OldCacheProbe -or $NewCacheProbe)
if($useSourceCache){
 Check ($OldCacheProbe -and $NewCacheProbe -and $OldCacheSourceCommit -ceq $manifest.source_commit -and $NewCacheSourceCommit -ceq $SourceCommit) 'Cache probes must use pinned old public source and the exact tested new source'
 $OldCacheProbe=(Resolve-Path -LiteralPath $OldCacheProbe).Path;$NewCacheProbe=(Resolve-Path -LiteralPath $NewCacheProbe).Path
 Check ((Machine $OldCacheProbe) -eq $m -and (Machine $NewCacheProbe) -eq $m) 'Cache probe is not native architecture'
}
Check ((Machine $oldExe) -eq $m -and ([Diagnostics.FileVersionInfo]::GetVersionInfo($oldExe)).ProductVersion -eq '0.9.5') 'Old official EXE architecture/version mismatch'

$profile=[Environment]::GetFolderPath('LocalApplicationData')
Check ([IO.Path]::GetPathRoot($profile) -eq 'C:\') 'Expected disposable C: user profile'
$programs=[Environment]::GetFolderPath('Programs')
$desktop=[Environment]::GetFolderPath('DesktopDirectory')
$startup=Join-Path ([Environment]::GetFolderPath('Startup')) 'CatCursorPure.lnk'
$legacyDesktop=Join-Path $desktop 'CatCursor Rust.lnk';$newDesktop=Join-Path $desktop 'ChasePaw.lnk'
$defaultDir=Join-Path $profile 'Programs\CatCursor Rust'
$customDir=Join-Path $profile ('Programs\ChasePaw-UpgradeQa-'+[guid]::NewGuid().ToString('N'))
$altDir=Join-Path $profile ('Programs\ChasePaw-RejectQa-'+[guid]::NewGuid().ToString('N'))
$customGroup='ChasePaw-Qa-'+[guid]::NewGuid().ToString('N')
$data=Join-Path $profile 'CatCursorPure';$legacyData=Join-Path $profile 'CatCursorRust';$upstreamData=Join-Path $profile 'CatCursor'
$regRoot='Software\Microsoft\Windows\CurrentVersion\Uninstall';$appKey='CatCursor.Rust_is1';$runKey='Software\Microsoft\Windows\CurrentVersion\Run';$runName='CatCursorPure'
$base=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Registry64)
$run=$base.CreateSubKey($runKey);$ws=New-Object -ComObject WScript.Shell
function Read-Reg{
 $k=$base.OpenSubKey("$regRoot\$appKey")
 if(-not $k){return $null}
 try{return [pscustomobject]@{name=[string]$k.GetValue('DisplayName');version=[string]$k.GetValue('DisplayVersion');dir=[string]$k.GetValue('InstallLocation');group=[string]$k.GetValue('Inno Setup: Icon Group');uninstall=[string]$k.GetValue('UninstallString')}}finally{$k.Dispose()}
}
function Reg-Count([string]$dir){
 # HKCU registry view can be shared: deduplicate only equal physical-looking
 # entries, reject divergent values, and require the sole registration HKCU.
 $found=@{}
 foreach($hive in @([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryHive]::LocalMachine)){
  foreach($view in @([Microsoft.Win32.RegistryView]::Registry64,[Microsoft.Win32.RegistryView]::Registry32)){
   $b=[Microsoft.Win32.RegistryKey]::OpenBaseKey($hive,$view);$k=$b.OpenSubKey($regRoot)
   try{if($k){foreach($n in $k.GetSubKeyNames()){$sub=$k.OpenSubKey($n);if(-not $sub){continue};try{
    $name=[string]$sub.GetValue('DisplayName');$loc=[string]$sub.GetValue('InstallLocation')
    $matchLoc=$false;if($loc){try{$matchLoc=SamePath $loc $dir}catch{}}
    if($n -eq $appKey -or $name -in @('CatCursor Rust','ChasePaw') -or $matchLoc){
     $key="$hive/$n";$val="$name|$loc|$([string]$sub.GetValue('DisplayVersion'))"
     if($found.ContainsKey($key)){Check ($found[$key] -eq $val) ('Divergent registry views: '+$key)}else{$found[$key]=$val}
    }
   }finally{$sub.Dispose()}}}}finally{if($k){$k.Dispose()};$b.Dispose()}
  }
 }
 return $found
}
function Get-Link([string]$path){
 if(-not(Test-Path -LiteralPath $path -PathType Leaf)){return $null}
 $l=$ws.CreateShortcut($path)
 return [pscustomobject]@{target=[string]$l.TargetPath;args=[string]$l.Arguments;sha=(Hash $path)}
}
function Owned-Link([string]$path,[string]$target,[string]$expectedArguments=''){
 $l=Get-Link $path
 if(-not $l -or -not $l.target){return $false}
 return ((SamePath $l.target $target) -and $l.args -ceq $expectedArguments)
}
function Menu-Link([string]$group,[string]$label){return Join-Path (Join-Path $programs $group) ($label+'.lnk')}
function Write-Link([string]$p,[string]$target,[string]$argumentsValue){
 $l=$ws.CreateShortcut($p);$l.TargetPath=$target;$l.Arguments=$argumentsValue;$l.Save()
 $readBack=$ws.CreateShortcut($p);Check ((SamePath $readBack.TargetPath $target) -and $readBack.Arguments -ceq $argumentsValue) 'Startup/display shortcut fixture did not preserve the requested arguments and path'
}
function Startup-Fixture([string]$target){
 $script:startupTarget=$target
 $script:startupCommand='"'+$target+'" --startup'
 $run.SetValue($runName,$script:startupCommand,[Microsoft.Win32.RegistryValueKind]::String)
 Write-Link $startup $target '--startup'
 $script:startupHash=Hash $startup
}
function Snapshot-Startup([string]$stage){
 $link=$null;if(Test-Path -LiteralPath $startup){$l=$ws.CreateShortcut($startup);$link=[ordered]@{target=$l.TargetPath;arguments=$l.Arguments;sha256=(Hash $startup)}}
 $reg=@{};foreach($view in @([Microsoft.Win32.RegistryView]::Registry32,[Microsoft.Win32.RegistryView]::Registry64)){
  $b=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,$view)
  try{$k=$b.OpenSubKey($runKey);if($k){try{$reg[$view.ToString()]=$k.GetValue($runName)}finally{$k.Dispose()}}else{$reg[$view.ToString()]=$null}}finally{$b.Dispose()}
 }
 $snapshot=[ordered]@{stage=$stage;link=$link;run=$reg;existing_handle_value=$run.GetValue($runName);expected=$script:startupCommand}
 $snapshot|ConvertTo-Json -Depth 4 -Compress|Tee-Object -FilePath (Join-Path $reportDir 'startup-diagnostics.jsonl') -Append|Write-Host
 return $snapshot
}
function Verify-Startup{
 Check ((Test-Path -LiteralPath $startup) -and (Hash $startup) -eq $script:startupHash -and (Owned-Link $startup $script:startupTarget '--startup')) 'Startup fixture bytes or exact target/arguments changed'
 $fresh=$base.OpenSubKey($runKey);try{Check ($null -ne $fresh -and $fresh.GetValue($runName) -ceq $script:startupCommand) 'Legacy Run fixture changed or removed'}finally{if($fresh){$fresh.Dispose()}}
}
$startupHash=$null;$startupCommand=$null;$startupTarget=$null;$files=@{}
function Snapshot-Data{
 $s=@{}
 foreach($root in @($data,$legacyData,$upstreamData)){if(Test-Path -LiteralPath $root){foreach($file in (Get-ChildItem -LiteralPath $root -Recurse -File)){$s[$file.FullName]=Hash $file.FullName}}}
 return $s
}
function Verify-Data{
 $next=Snapshot-Data
 Check ($next.Count -eq $script:files.Count) 'Data file count changed'
 foreach($p in $script:files.Keys){Check ($next.ContainsKey($p) -and $next[$p] -eq $script:files[$p]) ('Data file changed or disappeared: '+$p)}
}
function Invoke-Setup([string]$path,[string]$extra,[string]$label){
 $log=Join-Path $reportDir ($label+'.log')
 $p=Start-Process -FilePath $path -ArgumentList ('/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /LOG="'+$log+'" '+$extra) -Wait -PassThru
 return $p.ExitCode
}
function Verify-Installed([string]$dir,[string]$sha,[string]$version,[string]$name,[string]$group){
 $app=Join-Path $dir 'CatCursorRust.exe';Check ((Test-Path -LiteralPath $app) -and (Hash $app) -eq $sha) 'Installed EXE does not match exact released payload'
 Check ((Machine $app) -eq $m) 'Installed image architecture mismatch'
 $r=Read-Reg;Check ($null -ne $r -and $r.version -eq $version -and $r.name -ceq $name -and (SamePath $r.dir $dir) -and $r.group -ceq $group) ('Wrong installed registration: '+($r|ConvertTo-Json -Compress))
 $regs=Reg-Count $dir
 Check ($regs.Count -eq 1 -and $regs.ContainsKey('CurrentUser/CatCursor.Rust_is1')) 'Duplicate or wrong-scope uninstall registration'
 Check (@(Get-ChildItem -LiteralPath $dir -Filter 'unins*.exe' -File).Count -eq 1) 'Expected one uninstaller'
 if($version -eq '1.0.0'){Check ((Hash (Join-Path $dir 'THIRD-PARTY-LICENSES.txt')) -eq $licenseSha) 'Installed third-party licenses differ'}
}
function Uninstall([string]$dir,[string]$label){
 $u=@(Get-ChildItem -LiteralPath $dir -Filter 'unins*.exe' -File)
 Check ($u.Count -eq 1) 'Missing or duplicate uninstaller'
 Check ((Invoke-Setup $u[0].FullName '' $label) -eq 0) 'Uninstall failed'
 Check ((-not(Test-Path -LiteralPath (Join-Path $dir 'CatCursorRust.exe'))) -and $null -eq (Read-Reg)) 'Uninstall retained payload or registration'
 Check ((Reg-Count $dir).Count -eq 0) 'Uninstall left duplicate registration'
 Verify-Data
}
function Assert-OldUnchanged([string]$path,[string]$menuHash,[string]$desktopHash){
 Verify-Installed $path $oldSha '0.9.5' 'CatCursor Rust' 'CatCursor Rust'
 Verify-Data;Verify-Startup
 Check ((Hash (Menu-Link 'CatCursor Rust' 'CatCursor Rust')) -eq $menuHash -and (Hash $legacyDesktop) -eq $desktopHash) 'Rejected upgrade changed old display shortcuts'
}
function Run-NativeSmoke([string]$path,[string]$label='native-smoke'){
 $app=Join-Path $path 'CatCursorRust.exe';$smoke=Join-Path $qa $label;New-Item -ItemType Directory $smoke|Out-Null
 $old=$env:LOCALAPPDATA;$env:LOCALAPPDATA=Join-Path $smoke 'appdata'
 New-Item -ItemType Directory $env:LOCALAPPDATA|Out-Null
 try{$p=Start-Process -FilePath $app -ArgumentList '--benchmark-idle' -WorkingDirectory $smoke -PassThru
  if(-not $p.WaitForExit(120000)){Stop-Process -Id $p.Id -Force;throw 'New installed EXE smoke timed out'}
  Check ($p.ExitCode -eq 0 -and (Test-Path -LiteralPath (Join-Path $smoke 'benchmark.txt'))) 'New installed EXE failed native startup'
  Copy-Item -LiteralPath (Join-Path $smoke 'benchmark.txt') -Destination (Join-Path $reportDir ($label+'-benchmark.txt'))
 }finally{$env:LOCALAPPDATA=$old}
}
function Invoke-CacheProbe([string]$probe,[string]$mode,[string]$label){
 $prevLocal=$env:LOCALAPPDATA;$prevMark=$env:CHASEPAW_CACHE_QA
 $stdout=Join-Path $reportDir ($label+'.json');$stderr=Join-Path $reportDir ($label+'.log')
 $env:LOCALAPPDATA=$profile;$env:CHASEPAW_CACHE_QA='upgrade-v095-v100'
 try{
  $p=Start-Process -FilePath $probe -ArgumentList $mode -WorkingDirectory $qa -RedirectStandardOutput $stdout -RedirectStandardError $stderr -PassThru
  if(-not $p.WaitForExit(360000)){Stop-Process -Id $p.Id -Force;throw ('Native cache helper timed out: '+$label)}
  Check ($p.ExitCode -eq 0) ('Native cache helper failed: '+$label+' '+(Get-Content -LiteralPath $stderr -Raw))
  $proof=Get-Content -LiteralPath $stdout -Raw|ConvertFrom-Json
  Check ($proof.mode -ceq $mode -and $proof.architecture -ceq $Arch -and $proof.coat -eq 6 -and $proof.frames -eq 1698 -and $proof.file_unchanged_by_reads -and -not $proof.native_renderer_fallback -and $proof.frames_bgra_crop_sha256 -match '^[a-f0-9]{64}$') 'Native cache helper proof mismatch'
  $cacheRoot=Join-Path $data ([string]$proof.namespace);$actualPath=Join-Path $cacheRoot ('cat-6-'+[string]$proof.scale_bits+'.ccrp')
  Check ($proof.namespace -match '^frame-cache-v9-[a-f0-9]{64}(-arm64)?$' -and (SamePath $proof.path $actualPath) -and (Hash $actualPath) -eq $proof.pack_sha256 -and (Get-Item -LiteralPath $actualPath).Length -eq [int64]$proof.pack_bytes) 'Actual cache file/namespace/hash mismatch'
  return $proof
 }finally{
  if($null -eq $prevLocal){Remove-Item Env:LOCALAPPDATA -ErrorAction SilentlyContinue}else{$env:LOCALAPPDATA=$prevLocal}
  if($null -eq $prevMark){Remove-Item Env:CHASEPAW_CACHE_QA -ErrorAction SilentlyContinue}else{$env:CHASEPAW_CACHE_QA=$prevMark}
 }
}
function Generate-OldCache([string]$dir){
 # Normal, real installed v0.9.5 run on the disposable profile, with
 # System pointer, audio off, updates off, real baking on. No input
 # injection or fabricated cache records. Wait for atomic committed file.
 $oldLocal=$env:LOCALAPPDATA;$env:LOCALAPPDATA=$profile
 $p=Start-Process -FilePath (Join-Path $dir 'CatCursorRust.exe') -WorkingDirectory $qa -PassThru
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $magic=if($Arch -eq 'arm64'){'CCRA0009'}else{'CCRP0009'}
 $ready=$null
 try{while($timer.Elapsed.TotalSeconds -lt $CacheTimeoutSeconds){
   $p.Refresh();Check (-not $p.HasExited) 'Old installed executable exited before writing cache'
   foreach($f in @(Get-ChildItem -LiteralPath $data -Directory -Filter 'frame-cache-v9-*'|ForEach-Object{Get-ChildItem -LiteralPath $_.FullName -File -Filter 'cat-0-*.ccrp'})){
    try{$h=New-Object byte[] 88;$stream=[IO.File]::OpenRead($f.FullName);try{$n=$stream.Read($h,0,$h.Length)}finally{$stream.Dispose()}
      $pack=[Text.Encoding]::ASCII.GetString($h,24,64);$count=[BitConverter]::ToUInt32($h,20)
      if($n -eq 88 -and [Text.Encoding]::ASCII.GetString($h,0,8) -eq $magic -and [BitConverter]::ToUInt32($h,8) -eq 0 -and $count -gt 1000 -and $pack -match '^[a-f0-9]{64}$' -and $f.Directory.Name.StartsWith("frame-cache-v9-$pack") -and $f.Length -gt 88){
       $ready=[pscustomobject]@{path=$f.FullName;name=$f.Name;namespace=$f.Directory.Name;magic=$magic;count=$count;bytes=$f.Length;pack_sha256=$pack;sha256=(Hash $f.FullName);seconds=$timer.Elapsed.TotalSeconds};break
      }
    }catch{}
   }
   if($ready){break};Start-Sleep -Milliseconds 500
  }
  Check ($null -ne $ready) 'Actual old v0.9.5 baked cache did not commit'
 }finally{
  $p.Refresh();if(-not $p.HasExited){Stop-Process -Id $p.Id -Force;try{$p.WaitForExit(5000)|Out-Null}catch{}}
  $env:LOCALAPPDATA=$oldLocal
 }
 Check ((Hash $ready.path) -eq $ready.sha256) 'Old committed cache changed after shutdown'
 return $ready
}

$defaultApp=Join-Path $defaultDir 'CatCursorRust.exe';$customApp=Join-Path $customDir 'CatCursorRust.exe'
$foreign=(Join-Path $env:WINDIR 'System32\notepad.exe')
$foreignBrandHash=$null;$fixtureCreated=$false
try{
 Check ($null -eq (Read-Reg) -and (Reg-Count $defaultDir).Count -eq 0) 'Existing app registration; refusing nonisolated install'
 Check ((-not(Test-Path -LiteralPath $startup)) -and ($run.GetValueNames() -notcontains $runName)) 'Existing startup setting; refusing overwrite'
 foreach($p in @($defaultDir,$customDir,$altDir,$data,$legacyData,$upstreamData,$legacyDesktop,$newDesktop,(Join-Path $programs 'CatCursor Rust'),(Join-Path $programs 'ChasePaw'),(Join-Path $programs $customGroup))){Check (-not(Test-Path -LiteralPath $p)) ('Existing path in profile: '+$p)}
 $fixtureCreated=$true
 foreach($p in @($data,$legacyData,$upstreamData)){New-Item -ItemType Directory $p|Out-Null}
 $utf8=[Text.UTF8Encoding]::new($false)
 $pref=Join-Path $data 'preferences.txt'
 [IO.File]::WriteAllText($pref,("black"+[Environment]::NewLine+(@('78','1','opacity=93','pointer=1','sounds=0','baked=1','updates=0','updates_schema=1','language=en','rate=60','autoquiet=0') -join [Environment]::NewLine)+[Environment]::NewLine),$utf8)
 [IO.File]::WriteAllText((Join-Path $legacyData 'preferences.txt'),'legacy-rust-preserve-exactly',$utf8)
 [IO.File]::WriteAllText((Join-Path $upstreamData 'preferences.txt'),'upstream-preserve-exactly',$utf8)
 $prefHash=Hash $pref
 # Wrong architecture of the NEW setup must fail before any payload or registration.
 Check ((Invoke-Setup $WrongArchSetup '/TASKS=desktopicon /LANG=english' 'candidate-wrong-arch-clean') -ne 0) 'Wrong architecture accepted on clean profile'
 Check ($null -eq (Read-Reg) -and -not(Test-Path -LiteralPath $defaultApp)) 'Wrong-arch setup wrote registration or executable'
 # Official released Setup, not a manually copied EXE.
 Check ((Invoke-Setup $oldSetup '/TASKS=desktopicon /LANG=english' 'v095-install-default') -eq 0) 'Old official Setup failed'
 Verify-Installed $defaultDir $oldSha '0.9.5' 'CatCursor Rust' 'CatCursor Rust'
 Check ((Owned-Link (Menu-Link 'CatCursor Rust' 'CatCursor Rust') $defaultApp) -and (Owned-Link $legacyDesktop $defaultApp)) 'Old official shortcuts not created'
 $legacyMenuHash=Hash (Menu-Link 'CatCursor Rust' 'CatCursor Rust');$legacyDesktopHash=Hash $legacyDesktop
 $warmCache=$null;$oldSourceCache=$null
 if($useSourceCache){
  Run-NativeSmoke $defaultDir 'old-native-smoke'
  $oldSourceCache=Invoke-CacheProbe $OldCacheProbe 'cold' 'actual-v095-source-cache'
  $cache=[pscustomobject]@{provenance='pinned-v095-production-FrameCache';old_source_commit=$OldCacheSourceCommit;old_probe_sha256=(Hash $OldCacheProbe);path=$oldSourceCache.path;name=(Split-Path $oldSourceCache.path -Leaf);namespace=$oldSourceCache.namespace;count=$oldSourceCache.frames;bytes=$oldSourceCache.pack_bytes;pack_sha256=$oldSourceCache.asset_sha256;sha256=$oldSourceCache.pack_sha256;frames_bgra_crop_sha256=$oldSourceCache.frames_bgra_crop_sha256}
 }else{$cache=Generate-OldCache $defaultDir}
 Check ((Hash $pref) -eq $prefHash) 'Old native run unexpectedly changed test preferences'
 $script:files=Snapshot-Data
 Startup-Fixture $defaultApp
 $null=Snapshot-Startup 'old-fixture-before-upgrade'
 # Failed preflight leaves actual installed v095 and all fixture bytes intact.
 $created=$false;$mutex=[Threading.Mutex]::new($true,'Local\CatCursor.Windows',[ref]$created)
 try{Check $created 'Existing application mutex';Check ((Invoke-Setup $Setup '/TASKS=desktopicon /LANG=english' 'candidate-mutex-reject') -ne 0) 'Upgrade accepted while application running'}finally{if($created){$mutex.ReleaseMutex()};$mutex.Dispose()}
 Assert-OldUnchanged $defaultDir $legacyMenuHash $legacyDesktopHash
 Check ((Invoke-Setup $WrongArchSetup '/TASKS=desktopicon /LANG=english' 'candidate-wrong-arch-upgrade') -ne 0) 'Wrong-arch upgrade accepted'
 Assert-OldUnchanged $defaultDir $legacyMenuHash $legacyDesktopHash
 Check ((Invoke-Setup $Setup ('/DIR="'+$altDir+'" /TASKS=desktopicon /LANG=english') 'candidate-relocate-reject') -ne 0) 'Second install location accepted for same AppId'
 Check (-not(Test-Path -LiteralPath (Join-Path $altDir 'CatCursorRust.exe'))) 'Candidate installed at unapproved second location'
 Assert-OldUnchanged $defaultDir $legacyMenuHash $legacyDesktopHash
 # Ordinary default install/upgrade: no /DIR forcing the result.
 Check ((Invoke-Setup $Setup '/TASKS=desktopicon /LANG=english' 'candidate-upgrade-default') -eq 0) 'v095 -> v100 upgrade failed'
 Verify-Installed $defaultDir $sourceSha '1.0.0' 'ChasePaw' 'ChasePaw'
 Verify-Data;Verify-Startup
 $null=Snapshot-Startup 'candidate-after-upgrade'
 Check ((Owned-Link (Menu-Link 'ChasePaw' 'ChasePaw') $defaultApp) -and (Owned-Link $newDesktop $defaultApp)) 'New owned display shortcuts incorrect'
 Check ((-not(Test-Path -LiteralPath (Menu-Link 'CatCursor Rust' 'CatCursor Rust'))) -and (-not(Test-Path -LiteralPath $legacyDesktop))) 'Duplicate old owned display shortcuts retained'
 $newMenuHash=Hash (Menu-Link 'ChasePaw' 'ChasePaw');$newDesktopHash=Hash $newDesktop
 # The OLD released installer must refuse a downgrade of the actual v100 EXE.
 Check ((Invoke-Setup $oldSetup '/TASKS=desktopicon /LANG=english' 'v095-downgrade-reject') -ne 0) 'Official old Setup accepted downgrade'
 Verify-Installed $defaultDir $sourceSha '1.0.0' 'ChasePaw' 'ChasePaw';Verify-Data;Verify-Startup
 Check ((Hash (Menu-Link 'ChasePaw' 'ChasePaw')) -eq $newMenuHash -and (Hash $newDesktop) -eq $newDesktopHash) 'Rejected downgrade changed new display shortcuts'
 Run-NativeSmoke $defaultDir;Verify-Data
 if($useSourceCache){
  $warmCache=Invoke-CacheProbe $NewCacheProbe 'warm' 'actual-v100-warm-cache'
  Check ($warmCache.pack_sha256 -ceq $oldSourceCache.pack_sha256 -and $warmCache.frames_bgra_crop_sha256 -ceq $oldSourceCache.frames_bgra_crop_sha256 -and $warmCache.namespace -ceq $oldSourceCache.namespace -and $warmCache.pack_bytes -eq $oldSourceCache.pack_bytes) 'New production cache did not read identical old pack and all actual frame bytes'
  Verify-Data;Verify-Startup
 }
 $null=Snapshot-Startup 'after-native-smoke-before-uninstall'
 Uninstall $defaultDir 'candidate-uninstall-owned'
 $after=Snapshot-Startup 'after-uninstall'
 Check ($null -eq $after.link) 'Owned legacy startup link not removed'
 Check ($null -eq $after.run.Registry32 -and $null -eq $after.run.Registry64) 'Owned legacy startup Run value not removed'
 Check ((-not(Test-Path -LiteralPath (Menu-Link 'ChasePaw' 'ChasePaw'))) -and (-not(Test-Path -LiteralPath $newDesktop))) 'Owned new display shortcuts not removed'

 # Custom old path/group must be reused without explicit /DIR or /GROUP.
 Check ((Invoke-Setup $oldSetup ('/DIR="'+$customDir+'" /GROUP="'+$customGroup+'" /TASKS=desktopicon /LANG=english') 'v095-custom') -eq 0) 'Official custom-path old Setup failed'
 $observedOldGroup=(Read-Reg).group
 Check ($observedOldGroup -in @('CatCursor Rust',$customGroup)) 'Old official custom-path setup returned unexpected program group'
 Verify-Installed $customDir $oldSha '0.9.5' 'CatCursor Rust' $observedOldGroup
 $customGroupSeed='old-setup-native-group'
 if($observedOldGroup -cne $customGroup){
  # v0.9.5 hides the program-group page; its real Setup may ignore /GROUP.
  # Seed a historically valid prior custom-group record only in this isolated
  # test profile by moving the real old installer-owned link byte-for-byte.
  $oldMenu=Menu-Link $observedOldGroup 'CatCursor Rust';$customLegacyMenu=Menu-Link $customGroup 'CatCursor Rust'
  Check ((Owned-Link $oldMenu $customApp) -and -not(Test-Path -LiteralPath (Join-Path $programs $customGroup))) 'Custom-group fixture source not exclusively old installer owned'
  $oldMenuDigest=Hash $oldMenu;New-Item -ItemType Directory (Join-Path $programs $customGroup)|Out-Null
  Move-Item -LiteralPath $oldMenu -Destination $customLegacyMenu
  Check ((Hash $customLegacyMenu) -eq $oldMenuDigest -and (Owned-Link $customLegacyMenu $customApp)) 'Custom prior link move changed old installer-owned bytes or target'
  $rk=$base.OpenSubKey("$regRoot\$appKey",$true)
  try{
   Check ($null -ne $rk -and (SamePath ([string]$rk.GetValue('InstallLocation')) $customDir) -and [string]$rk.GetValue('Inno Setup: Icon Group') -ceq $observedOldGroup) 'Old registration changed before isolated custom group seed'
   $rk.SetValue('Inno Setup: Icon Group',$customGroup,[Microsoft.Win32.RegistryValueKind]::String)
  }finally{if($rk){$rk.Dispose()}}
  $customGroupSeed='synthetic metadata+exact owned shortcut from real installed v095'
 }
 Verify-Installed $customDir $oldSha '0.9.5' 'CatCursor Rust' $customGroup
 Check (Owned-Link (Menu-Link $customGroup 'CatCursor Rust') $customApp) 'Old custom-group fixture not a real owned link'
 [ordered]@{observed_old_group=$observedOldGroup;prior_group_fixture=$customGroupSeed;prior_group=$customGroup;old_owned_link_sha256=(Hash (Menu-Link $customGroup 'CatCursor Rust'))}|ConvertTo-Json|Set-Content -Encoding utf8 (Join-Path $reportDir 'custom-group-fixture.json')
 Startup-Fixture $foreign
 # Foreign NEW brand display link collision: preserve foreign bytes AND keep
 # the valid old owned link instead of deleting the last working desktop link.
 Write-Link $newDesktop $foreign ''
 $script:foreignBrandHash=Hash $newDesktop
 Check ((Invoke-Setup $Setup '/TASKS=desktopicon /LANG=chinesesimplified' 'candidate-custom-upgrade-foreign') -eq 0) 'Custom directory/group upgrade failed'
 Verify-Installed $customDir $sourceSha '1.0.0' 'ChasePaw' $customGroup
 Verify-Data;Verify-Startup
 Check ((Owned-Link (Menu-Link $customGroup 'ChasePaw') $customApp) -and (-not(Test-Path -LiteralPath (Menu-Link $customGroup 'CatCursor Rust')))) 'Custom-group old/new owned label migration failed'
 Check ((Hash $newDesktop) -eq $script:foreignBrandHash -and (Owned-Link $legacyDesktop $customApp)) 'Foreign branded link overwritten or last owned old desktop link removed'
 Uninstall $customDir 'candidate-uninstall-foreign'
 Verify-Startup
 Check ((Hash $newDesktop) -eq $script:foreignBrandHash) 'Foreign branded desktop link lost on uninstall'
 Check ((-not(Test-Path -LiteralPath (Menu-Link $customGroup 'ChasePaw'))) -and (-not(Test-Path -LiteralPath $legacyDesktop))) 'Owned custom upgrade links retained after uninstall'

 $summary=[ordered]@{source_commit=$SourceCommit;architecture=$Arch;official_old_release='v0.9.5';old_release_manifest_sha256=(Hash $oldManifest);old_release_checksums_sha256=(Hash $oldSums);old_setup_sha256=$oldSetupSha;old_exe_sha256=$oldSha;candidate_setup_sha256=$setupSha;candidate_exe_sha256=$sourceSha;wrong_arch_setup_sha256=$wrongSha;third_party_sha256=$licenseSha;actual_old_cache=$cache;old_normal_auto_bake_verified=(-not $useSourceCache);old_source_cache_probe_verified=$useSourceCache;old_native_smoke_verified=$true;new_warm_cache_read_verified=($null -ne $warmCache);new_warm_cache=$warmCache;new_cache_probe_sha256=if($useSourceCache){Hash $NewCacheProbe}else{$null};new_cache_source_commit=$NewCacheSourceCommit;preserved_data_files=$script:files.Count;default_in_place_upgrade=$true;custom_path_and_group_preserved=$true;custom_group_seed=$customGroupSeed;observed_old_group=$observedOldGroup;same_appid_one_registration=$true;exact_payload_native_smoke=$true;owned_startup_unchanged_then_removed=$true;foreign_startup_preserved=$true;old_owned_shortcuts_migrated_without_duplicates=$true;foreign_new_display_link_preserved=$true;wrong_arch_rejected=$true;downgrade_rejected=$true;different_install_path_rejected=$true;mutex_failed_preflight_preserved_old_install=$true;uninstall_preserved_prefs_and_actual_cache=$true;transactional_mid_install_failure_tested=$false}
 $summary|ConvertTo-Json -Depth 8|Set-Content -Encoding utf8 (Join-Path $reportDir 'upgrade-proof.json')
 Write-Output ('UPGRADE_QA_PASS arch='+$Arch+' old='+$oldSha+' new='+$sourceSha+' real-cache='+$cache.sha256+' preflight=no-change downgrade=blocked wrong-arch=blocked registration=one')
}finally{
 if($fixtureCreated){
  $r=Read-Reg
  if($r -and ((SamePath $r.dir $defaultDir) -or (SamePath $r.dir $customDir))){
   $u=Get-ChildItem -LiteralPath $r.dir -Filter 'unins*.exe' -File -ErrorAction SilentlyContinue|Select-Object -First 1
   if($u){Invoke-Setup $u.FullName '' 'qa-cleanup-uninstaller'|Out-Null}
  }
  if($script:startupHash -and (Test-Path -LiteralPath $startup) -and (Hash $startup) -eq $script:startupHash){Remove-Item -LiteralPath $startup}
  if($script:startupCommand -and $run.GetValue($runName) -ceq $script:startupCommand){$run.DeleteValue($runName,$false)}
  if($script:foreignBrandHash -and (Test-Path -LiteralPath $newDesktop) -and (Hash $newDesktop) -eq $script:foreignBrandHash){Remove-Item -LiteralPath $newDesktop}
  foreach($root in @($data,$legacyData,$upstreamData)){if(Test-Path -LiteralPath $root){Remove-Item -LiteralPath $root -Recurse -Force}}
 }
 $run.Dispose();$base.Dispose()
}
