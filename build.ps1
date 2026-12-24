# Builds Lavaro.exe, Lavaro-Setup.exe, and Lavaro-Portable.zip into dist\.  Usage: .\build.ps1 [-Test]
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PSScriptRoot\target" }
function Invoke-Cargo { cargo @args; if ($LASTEXITCODE) { throw "cargo $args failed" } }

# Keep local folder names out of the released programs.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
# vcruntime140.dll is linked in because a clean Windows does not have it. The rest (ucrt) comes with Windows 10.
$env:RUSTFLAGS = "-C target-feature=+crt-static -C link-arg=/NODEFAULTLIB:libucrt.lib -C link-arg=/DEFAULTLIB:ucrt.lib --remap-path-prefix=$cargoHome=cargo --remap-path-prefix=$PSScriptRoot=lavaro"
New-Item -ItemType Directory -Force dist | Out-Null
if ($Test) { Invoke-Cargo test --locked -p lavaro }
Invoke-Cargo build --locked --release -p lavaro
Copy-Item "$target\release\lavaro.exe" dist\Lavaro.exe -Force
# The installer embeds dist\Lavaro.exe, so it is built second.
Invoke-Cargo build --locked --release -p lavaro-setup
Copy-Item "$target\release\lavaro-setup.exe" dist\Lavaro-Setup.exe -Force
# Portable: Lavaro keeps everything in a "data" folder when one sits next to Lavaro.exe.
$portable = "$target\portable\Lavaro"
if (Test-Path "$target\portable") { Remove-Item "$target\portable" -Recurse -Force }
New-Item -ItemType Directory -Force "$portable\data" | Out-Null
Copy-Item dist\Lavaro.exe $portable
Copy-Item assets\portable.txt "$portable\data\README.txt"
Copy-Item LICENSE "$portable\LICENSE.txt"
Copy-Item THIRD-PARTY-NOTICES.txt $portable
Compress-Archive -Path $portable -DestinationPath dist\Lavaro-Portable.zip -Force
Get-ChildItem dist\*.exe, dist\*.zip | ForEach-Object { '{0,-20} {1,8:N0} KB  {2}' -f $_.Name, ($_.Length / 1KB), (Get-FileHash $_ -Algorithm SHA256).Hash }
