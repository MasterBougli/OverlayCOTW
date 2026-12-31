$ErrorActionPreference = 'Stop'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Installer Rust stable via rustup.rs et Visual Studio Build Tools C++ avec Windows SDK, puis relancer.'
}
rustup target add x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) { throw 'Échec installation de la cible Rust' }
rustc --version
cargo --version
Write-Output 'Préparation vérifiée. Le compilateur MSVC et Windows SDK doivent être installés.'
