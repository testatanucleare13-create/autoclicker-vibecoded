param(
    [string]$Target = "x86_64-pc-windows-msvc"
)

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$manifest = Get-Content (Join-Path $root "Cargo.toml") -Raw
$versionMatch = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"')
if (-not $versionMatch.Success) {
    throw "Non riesco a leggere la versione da Cargo.toml"
}
$version = $versionMatch.Groups[1].Value

cargo build --manifest-path (Join-Path $root "Cargo.toml") --release --target $Target
if ($LASTEXITCODE -ne 0) {
    throw "Compilazione Windows fallita (codice $LASTEXITCODE)"
}

$targetDir = Join-Path $root "target"
$stage = Join-Path $targetDir "autoclicker-portable-windows"
$appDir = Join-Path $stage "AutoClicker"
$archive = Join-Path $targetDir "autoclicker-$version-windows-x86_64-portable.zip"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item $appDir -ItemType Directory -Force | Out-Null

Copy-Item (Join-Path $targetDir "$Target\release\autoclicker.exe") $appDir
Copy-Item (Join-Path $PSScriptRoot "autoclicker.ico") $appDir
Copy-Item (Join-Path $PSScriptRoot "autoclicker.exe.manifest") $appDir
Copy-Item (Join-Path $root "README.md") $appDir
Compress-Archive -Path $appDir -DestinationPath $archive -Force
Write-Output "Creato: $archive"
