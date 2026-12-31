param([ValidateSet('x64','arm64')][string]$Arch)
$ErrorActionPreference='Stop'
$root=$PWD.Path
$target=if($Arch -eq 'arm64'){'aarch64-pc-windows-msvc'}else{'x86_64-pc-windows-msvc'}
$expected=if($Arch -eq 'arm64'){'Arm64'}else{'X64'}
$actual=[Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
if($actual -ne $expected){throw "Need native $expected OS, got $actual"}
& "$root/qa/v092/init-msvc.ps1" -TargetArch $Arch
$results="$root/chasepaw-ui-evidence";New-Item -Force -ItemType Directory $results|Out-Null
rustc -vV | Set-Content "$results/rust-version.txt"
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber | ConvertTo-Json | Set-Content "$results/runner-os.json"
git rev-parse HEAD | Set-Content "$results/qa-head.txt"
'cf15185be2432e7c671750b1d73b64cb0fa041ec'|Set-Content "$results/candidate-source.txt"
if((Get-Content Cargo.toml -Raw) -notmatch '(?m)^version = "1\.0\.0"\r?$'){throw 'candidate package version is not 1.0.0'}
cargo test --locked --release --target $target --bin CatCursorRust tray_shortcuts_and_native_menu_contract -- --test-threads=1 2>&1|Tee-Object "$results/native-menu-test.log"
if($LASTEXITCODE -ne 0){throw 'real production HMENU unit contract failed'}
$menuLog=Get-Content -Raw "$results/native-menu-test.log"
if($menuLog -notmatch 'app::tray_shortcuts_and_native_menu_contract' -or $menuLog -notmatch '1 passed'){throw 'actual native menu contract not executed'}
cargo build --locked --release --target $target --bin CatCursorRust --example v081_scroll_qa --example ui_contract_qa 2>&1|Tee-Object "$results/build.log"
if($LASTEXITCODE -ne 0){throw 'visual QA build failed'}
$bin="$root/target/$target/release";$exe="$bin/CatCursorRust.exe"
$v=[Diagnostics.FileVersionInfo]::GetVersionInfo($exe)
$v|Select-Object FileDescription,FileVersion,ProductVersion,ProductName,OriginalFilename|ConvertTo-Json|Set-Content "$results/version-resource.json"
if($v.FileVersion -ne '1.0.0' -or $v.ProductVersion -ne '1.0.0' -or $v.FileDescription -ne 'ChasePaw for Windows' -or $v.ProductName -ne 'CatCursor Rust'){throw 'candidate PE version/description/legacy product identity mismatched'}
Get-FileHash $exe -Algorithm SHA256|ConvertTo-Json|Set-Content "$results/qa-exe-hash.json"
$env:LOCALAPPDATA="$results/isolated-settings";New-Item -Force -ItemType Directory $env:LOCALAPPDATA|Out-Null
& "$bin/examples/ui_contract_qa.exe" 2>&1|Tee-Object "$results/legacy-ui.log"
if($LASTEXITCODE -ne 0){throw 'actual legacy settings contract failed'}
& "$bin/examples/v081_scroll_qa.exe" brand-only "$results/brand" 2>&1|Tee-Object "$results/brand.log"
if($LASTEXITCODE -ne 0){throw 'actual ChasePaw brand window capture failed'}
if((Get-Content -Raw "$results/brand.log") -notmatch 'CHASEPAW_BRAND_ONLY_PASS'){throw 'brand-only native gate missing'}
& "$bin/examples/v081_scroll_qa.exe" fixed "$results/scroll" 2>&1|Tee-Object "$results/scroll.log"
if($LASTEXITCODE -ne 0){throw 'actual native scroll/brand/scale/theme regression'}
$log=Get-Content -Raw "$results/scroll.log";$sum=Get-Content -Raw "$results/scroll/summary.txt"
if(([regex]::Matches($log,'TITLE_ICON_DPI_PASS:')).Count -ne 24 -or ([regex]::Matches($log,'CHASEPAW_NATIVE_BRAND_PASS:')).Count -ne 2){throw 'missing actual title/icon checks'}
foreach($check in @('cases=24','checkpoints=168','live_diff_cases=0','unstable_clean_cases=0','bad_child_hits=0','bad_click_cases=0','top_roundtrip_diff_cases=0')){if(!$sum.Contains($check)){throw "scroll gate missing $check"}}
# Lossless PNG for actual native screen evidence; retain raw BMP if conversion fails.
Add-Type -AssemblyName System.Drawing
function Mean-Brightness([string]$Path){
 $b=[System.Drawing.Bitmap]::new($Path)
 try{$sum=0.0;$n=0;for($y=8;$y -lt $b.Height-8;$y+=8){for($x=8;$x -lt $b.Width-8;$x+=8){$p=$b.GetPixel($x,$y);$sum+=($p.R+$p.G+$p.B)/3.0;$n++}};return $sum/$n}finally{$b.Dispose()}
}
$ld=@(Get-ChildItem "$results/scroll" -Directory|Where-Object Name -match '^actual-dpi.*-light-wide');$dd=@(Get-ChildItem "$results/scroll" -Directory|Where-Object Name -match '^actual-dpi.*-dark-wide')
if($ld.Count -ne 1 -or $dd.Count -ne 1){throw 'missing actual-DPI light/dark captures'}
$l=Mean-Brightness (Join-Path $ld[0].FullName 'window-top.bmp');$d=Mean-Brightness (Join-Path $dd[0].FullName 'window-top.bmp')
"actual light client mean=$l; dark=$d; delta=$($l-$d)"|Set-Content "$results/theme-brightness.txt"
if($l-$d -lt 20){throw 'actual native light and dark screenshots insufficiently distinct'}
Get-ChildItem "$results/scroll","$results/brand" -Recurse -Filter '*.bmp' | ForEach-Object {
 $img=[System.Drawing.Image]::FromFile($_.FullName)
 try{$img.Save([IO.Path]::ChangeExtension($_.FullName,'.png'),[System.Drawing.Imaging.ImageFormat]::Png)}finally{$img.Dispose()}
}
& "$root/qa/chasepaw-visual/tray.ps1" -Exe $exe -Out "$results/tray"
if($LASTEXITCODE -ne 0){throw 'real tray visual harness failed'}
