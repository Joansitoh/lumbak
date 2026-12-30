# Builds the program that ships, target/release/lumbak.exe: as `cargo build --release`, but Rust's own library is built with it,
# for size, instead of the ready-made one, which is built for speed. 270 KB less. It is the same source and the same stable
# compiler: RUSTC_BOOTSTRAP only lets cargo take the flag, which has no stable name yet.
#   rustup component add rust-src
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$target = 'x86_64-pc-windows-msvc'
$env:RUSTC_BOOTSTRAP = 1
try { cargo build --release -p lumbak --target $target '-Zbuild-std=std,panic_abort' '-Zbuild-std-features=optimize_for_size' } finally { $env:RUSTC_BOOTSTRAP = $null }
if ($LASTEXITCODE) { exit 1 }
New-Item -ItemType Directory -Force target/release | Out-Null
Copy-Item "target/$target/release/lumbak.exe" target/release/lumbak.exe -Force
