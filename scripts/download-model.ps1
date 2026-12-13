$ErrorActionPreference = "Stop"

$models = Join-Path $env:LOCALAPPDATA "AdvancedVoiceControl\models"
$destination = Join-Path $models "ggml-small.bin"
$source = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"

New-Item -ItemType Directory -Force -Path $models | Out-Null

if (Test-Path $destination) {
    throw "Model already exists at $destination. Move it first if you intend to replace it."
}

Write-Host "Downloading the Whisper small GGML model. This is a large file."
Invoke-WebRequest -Uri $source -OutFile $destination

$file = Get-Item $destination
if ($file.Length -lt 100MB) {
    Remove-Item $destination -Force
    throw "The downloaded file is unexpectedly small and has been removed."
}

Write-Host "Model downloaded to $($file.FullName)"
Write-Host "Review the upstream model licence and source before redistribution."
