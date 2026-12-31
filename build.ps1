$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    # Omit local paths from panic locations embedded in browser assets.
    $flags = @()
    if ($previousFlags) { $flags += $previousFlags }
    elseif ($env:RUSTFLAGS) { $flags += $env:RUSTFLAGS -split ' ' }
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $flags += "--remap-path-prefix=$cargoHome=/cargo"
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    $target = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).target_directory
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $wasm = Join-Path $target 'wasm32-unknown-unknown/release/binhdinh_flood_warning.wasm'
    cargo build --locked --release --lib --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw 'Browser build failed' }
    wasm-bindgen $wasm --target web --no-typescript --remove-name-section --out-dir 'static/js' --out-name 'dashboard'
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed' }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
    Pop-Location
}
