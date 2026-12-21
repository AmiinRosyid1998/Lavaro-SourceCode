# Builds Madify.exe and Madify-Setup.exe into dist\.  Usage: .\build.ps1 [-Test]
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PSScriptRoot\target" }
function Invoke-Cargo { cargo @args; if ($LASTEXITCODE) { throw "cargo $args failed" } }

# Keep local folder names out of the released programs.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
$env:RUSTFLAGS = "--remap-path-prefix=$cargoHome=cargo --remap-path-prefix=$PSScriptRoot=madify"
New-Item -ItemType Directory -Force dist | Out-Null
if ($Test) { Invoke-Cargo test -p madify }
Invoke-Cargo build --release -p madify
Copy-Item "$target\release\madify.exe" dist\Madify.exe -Force
# The installer embeds dist\Madify.exe, so it is built second.
Invoke-Cargo build --release -p madify-setup
Copy-Item "$target\release\madify-setup.exe" dist\Madify-Setup.exe -Force
Get-ChildItem dist\*.exe | ForEach-Object { '{0,-18} {1,8:N0} KB  {2}' -f $_.Name, ($_.Length / 1KB), (Get-FileHash $_ -Algorithm SHA256).Hash }
