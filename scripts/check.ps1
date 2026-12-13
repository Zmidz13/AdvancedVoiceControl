# Run from any directory. No provider, microphone or downloaded model required.
[CmdletBinding()]
param([switch]$Offline, [switch]$Release)
$ErrorActionPreference = 'Stop'
$previous = $env:CARGO_NET_OFFLINE
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if ($Offline) { $env:CARGO_NET_OFFLINE = 'true' }
    function Invoke-AvcCargo {
        Write-Host "cargo $args"
        & cargo @args
        if ($LASTEXITCODE -ne 0) { throw "cargo $args failed ($LASTEXITCODE)" }
    }
    Invoke-AvcCargo fmt --all '--' --check
    Invoke-AvcCargo clippy --locked --workspace --all-targets --all-features '--' -D warnings
    Invoke-AvcCargo test --locked --workspace --all-features
    if ($Release) { Invoke-AvcCargo build --locked --release }
} finally {
    $env:CARGO_NET_OFFLINE = $previous
    Pop-Location
}
