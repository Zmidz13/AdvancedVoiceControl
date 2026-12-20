$ErrorActionPreference = "Stop"
$ProgressPreference = "Continue"

$models = Join-Path $env:LOCALAPPDATA "AdvancedVoiceControl\models"
$destination = Join-Path $models "ggml-small.bin"
$source = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"

# Pinned upstream size and SHA-256 (the LFS object id published by Hugging
# Face for ggml-small.bin in ggerganov/whisper.cpp). Keep these in sync with
# DEFAULT_MODEL_SIZE / DEFAULT_MODEL_SHA256 in
# crates/avc-speech/src/model_download.rs.
$expectedSize = 487601967
$expectedSha256 = "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b"

# Download next to the destination so the final move is on one filesystem.
$temporary = "$destination.download-part"

New-Item -ItemType Directory -Force -Path $models | Out-Null

if (Test-Path $destination) {
    throw "Model already exists at $destination and was kept unchanged. Move it first if you intend to replace it."
}

Write-Host "Source: ggml-small.bin from ggerganov/whisper.cpp on Hugging Face (MIT licence)."
Write-Host "Downloading the Whisper small GGML model with progress shown. This is a large file (465 MiB)."
Write-Host "Press Ctrl+C to cancel; the partial download is removed and any existing model is kept."

$installed = $false
try {
    Invoke-WebRequest -Uri $source -OutFile $temporary

    $file = Get-Item $temporary
    if ($file.Length -ne $expectedSize) {
        throw "The downloaded file has an invalid size ($($file.Length) bytes, expected $expectedSize bytes) and has been removed."
    }

    $actualSha256 = (Get-FileHash -Path $temporary -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualSha256 -ne $expectedSha256) {
        throw "The downloaded file failed SHA-256 verification (expected $expectedSha256, got $actualSha256) and has been removed."
    }

    # Same-directory move: the model appears at $destination only complete.
    Move-Item -Path $temporary -Destination $destination
    $installed = $true
}
finally {
    if (-not $installed -and (Test-Path $temporary)) {
        Remove-Item $temporary -Force
    }
}

Write-Host "Model downloaded and verified (size and SHA-256) at $destination"
Write-Host "Source: ggerganov/whisper.cpp on Hugging Face. Review the upstream MIT licence before redistribution; model weights are not distributed with this repository."
