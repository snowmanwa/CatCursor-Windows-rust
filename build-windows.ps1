# Build from a Visual Studio x64 Developer PowerShell with MSVC linker + Windows SDK resource compiler and Rust installed.
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo test --locked --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw "Rust tests failed" }
cargo build --locked --release --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw "Build failed" }
Get-FileHash -Algorithm SHA256 -LiteralPath .\target\x86_64-pc-windows-msvc\release\CatCursorRust.exe
