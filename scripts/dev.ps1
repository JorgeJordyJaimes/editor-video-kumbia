# Levanta la app de escritorio con recarga del frontend.
# Uso: ./scripts/dev.ps1
$ErrorActionPreference = "Stop"
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    npm --prefix apps/desktop run dev
}
finally {
    Pop-Location
}
