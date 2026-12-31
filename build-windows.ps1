# Build the native Rust app from MSVC and Windows SDK, no external runtime.
param([ValidateSet('x64','arm64')][string]$TargetArch='x64')
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$target=if($TargetArch -eq 'arm64'){'aarch64-pc-windows-msvc'}else{'x86_64-pc-windows-msvc'}
& "$PSScriptRoot/qa/v092/init-msvc.ps1" -TargetArch $TargetArch
$native=if($TargetArch -eq 'arm64'){'Arm64'}else{'X64'}
if([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -eq $native){
 cargo test --locked --target $target
 if($LASTEXITCODE -ne 0){throw 'Rust tests failed'}
}else{Write-Warning "Cross-compiling only; native QA must run on $native Windows."}
cargo build --locked --release --target $target
if($LASTEXITCODE -ne 0){throw 'Build failed'}
Get-FileHash -Algorithm SHA256 -LiteralPath ".\target\$target\release\CatCursorRust.exe"
