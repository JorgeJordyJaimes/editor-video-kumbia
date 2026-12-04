# Verificación completa, en el mismo orden que CI.
# Uso: ./scripts/check.ps1
$ErrorActionPreference = "Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $steps = @(
        @{ Name = "fmt workspace"; Command = { cargo fmt --all --check } },
        @{ Name = "clippy workspace"; Command = { cargo clippy --workspace --all-targets -- -D warnings } },
        @{ Name = "tests workspace"; Command = { cargo test --workspace } },
        @{ Name = "fmt app"; Command = { cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml --all --check } },
        @{ Name = "clippy app"; Command = { cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets -- -D warnings } },
        @{ Name = "tests app"; Command = { cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml } },
        @{ Name = "tests frontend"; Command = { npm --prefix apps/desktop run test } },
        @{ Name = "build frontend"; Command = { npm --prefix apps/desktop run build } }
    )

    foreach ($step in $steps) {
        Write-Host "==> $($step.Name)" -ForegroundColor Cyan
        & $step.Command
        if ($LASTEXITCODE -ne 0) {
            throw "Falló: $($step.Name)"
        }
    }

    Write-Host "Todo verde." -ForegroundColor Green
}
finally {
    Pop-Location
}
