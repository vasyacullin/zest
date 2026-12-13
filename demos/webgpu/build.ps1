param([string]$Bindgen="wasm-bindgen", [switch]$Release)
$ErrorActionPreference="Stop"
Push-Location "$PSScriptRoot/../.."
try {
  $profile=if($Release){"release"}else{"dev"}
  $directory=if($Release){"release"}else{"debug"}
  cargo build --locked -p zest-browser --target wasm32-unknown-unknown --profile $profile
  if ($LASTEXITCODE) {throw "WebAssembly build failed"}
  $target=(cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).target_directory
  & $Bindgen "$target/wasm32-unknown-unknown/$directory/zest_browser.wasm" --target web --out-dir "$PSScriptRoot/pkg"
  if ($LASTEXITCODE) {throw "wasm-bindgen failed. Match the CLI version to Cargo.lock."}
} finally {Pop-Location}
