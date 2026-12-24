# Signs dist\Lavaro-Setup.exe so that Lavaro accepts it as an update.
#   .\sign-update.ps1 -NewKey -Key D:\keys\lavaro.pem   creates the key once (asks for a passphrase)
#   .\sign-update.ps1 -Key D:\keys\lavaro.pem           signs a release after build.ps1
# The private key must stay out of this repository and off GitHub. Keep a backup: without it, installed
# copies can no longer be updated. assets\update.pub is public and belongs in the repository.
param([Parameter(Mandatory)][string]$Key, [switch]$NewKey)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$ssl = (Get-Command openssl -ErrorAction SilentlyContinue).Source
if (-not $ssl) { $ssl = "$env:ProgramFiles\Git\usr\bin\openssl.exe" }
if (-not (Test-Path $ssl)) { throw 'openssl.exe was not found. Git for Windows includes it.' }
function Invoke-Ssl { & $ssl @args; if ($LASTEXITCODE) { throw 'openssl failed' } }
$Key = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Key)
if ($Key.StartsWith("$PSScriptRoot\", 'OrdinalIgnoreCase')) { throw 'Keep the private key outside this folder.' }
$pub = 'assets\update.pub'

if ($NewKey) {
  if ((Test-Path $Key) -or (Test-Path $pub)) { throw "$Key or $pub already exists. Installed copies only trust the existing key." }
  Invoke-Ssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -aes-256-cbc -out $Key
  Invoke-Ssl pkey -in $Key -pubout -out $pub
  "Created $Key and $pub. Back up the key, then run build.ps1."
  return
}

if (-not (Test-Path $pub)) { throw "$pub is missing. Run with -NewKey first, then build again." }
$setup = 'dist\Lavaro-Setup.exe'
$version = ([regex]'(?m)^version = "(.+?)"').Match((Get-Content Cargo.toml -Raw)).Groups[1].Value
$sha = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
$msg = [IO.Path]::GetTempFileName(); $der = [IO.Path]::GetTempFileName()
try {
  # The version is signed too, so an old installer cannot be offered as a new one.
  [IO.File]::WriteAllText($msg, "Lavaro update`n$version`n$sha`n")
  Invoke-Ssl dgst -sha256 -sign $Key -out $der $msg
  Invoke-Ssl dgst -sha256 -verify $pub -signature $der $msg
  [IO.File]::WriteAllText("$PSScriptRoot\$setup.sig", [Convert]::ToBase64String([IO.File]::ReadAllBytes($der)))
} finally { Remove-Item $msg, $der }
"Signed version $version. Upload $setup and $setup.sig to the GitHub release tagged v$version."
