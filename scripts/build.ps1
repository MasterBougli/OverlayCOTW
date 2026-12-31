$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw 'Formatage invalide' }
    cargo check --workspace --locked
    if ($LASTEXITCODE -ne 0) { throw 'Vérification échouée' }
    cargo clippy --workspace --all-targets --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw 'Clippy échoué' }
    cargo test --workspace --locked
    if ($LASTEXITCODE -ne 0) { throw 'Tests échoués' }
    cargo build --workspace --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Compilation échouée' }
} finally { Pop-Location }
