$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"
cargo run --quiet --example bake_nucleotides
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cargo build --release --target wasm32-unknown-unknown
if ($LASTEXITCODE) { exit $LASTEXITCODE }
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/living_in_a_cell.wasm
if ($LASTEXITCODE) { exit $LASTEXITCODE }

