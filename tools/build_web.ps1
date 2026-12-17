# Rebuilds ASHVEIL for WebAssembly (GitLab Pages -> public/ashveil.wasm)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

cargo build --release --target wasm32-unknown-unknown
Copy-Item -Force "target\wasm32-unknown-unknown\release\ashveil.wasm" "public\ashveil.wasm"
Write-Host "Updated public\ashveil.wasm ($([math]::Round((Get-Item 'public\ashveil.wasm').Length / 1MB, 2)) MB)"
