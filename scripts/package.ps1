param(
    [string]$Compiler = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    [string]$Target = 'C:\AVC-Build-alpha2'
)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."
$env:CARGO_TARGET_DIR = $Target
$env:RUSTFLAGS = "--remap-path-prefix=$HOME=C:\build"
cargo build --release --locked
if ($LASTEXITCODE) { throw 'Release build failed' }
$exe = Join-Path $Target 'release\avc-desktop.exe'
$bytes = [IO.File]::ReadAllBytes($exe)
foreach ($encoding in [Text.Encoding]::ASCII,[Text.Encoding]::Unicode) {
    if ($encoding.GetString($bytes).Contains($HOME,[StringComparison]::OrdinalIgnoreCase)) {
        throw 'Personal build path found'
    }
}
New-Item -ItemType Directory -Force dist/alpha3,dist/portable3 | Out-Null
Copy-Item $exe dist/portable3/AdvancedVoiceControl.exe
Copy-Item LICENSE,LICENSE-MIT,LICENSE-APACHE,README.md,README.pt-PT.md,CHANGELOG.md dist/portable3
Compress-Archive -Path 'dist/portable3/*' -DestinationPath 'dist/alpha3/AdvancedVoiceControl-0.1.0-alpha.3-Portable-x64.zip' -Force
& $Compiler /Qp scripts/setup.iss
if ($LASTEXITCODE) { throw 'Setup build failed' }
Get-ChildItem dist/alpha3 -File | Where-Object Extension -In '.zip','.exe' |
    Get-FileHash -Algorithm SHA256 | ForEach-Object {
        "$($_.Hash.ToLowerInvariant())  $([IO.Path]::GetFileName($_.Path))"
    } | Set-Content dist/alpha3/SHA256SUMS.txt -Encoding ascii
