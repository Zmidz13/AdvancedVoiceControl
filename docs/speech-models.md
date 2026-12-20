# Speech models

AVC uses the whisper.cpp runtime through the Rust whisper-rs adapter. The speech path is local: audio is captured only during Right-Ctrl push-to-talk, resampled to mono 16 kHz, transcribed on-device and then discarded from memory after the request lifecycle.

## Default model

The default configuration expects ggml-small.bin from the ggerganov/whisper.cpp model repository. The weights are not included in the repository and must never be committed to Git (.gitignore excludes ggml-*.bin files and partial downloads). Download them from the app (Settings, when the model is missing) or with scripts/download-model.ps1, or obtain a compatible GGML model from the upstream project.

Source and licence: ggml-small.bin, ggerganov/whisper.cpp on Hugging Face (https://huggingface.co/ggerganov/whisper.cpp), MIT licence as published on the upstream model card and in the whisper.cpp repository. Review the upstream licence before redistributing the weights; this repository does not redistribute them.

The GGML format is specific to whisper.cpp. Faster-Whisper/CTranslate2 model folders and ONNX/PyTorch checkpoints cannot be renamed and loaded as GGML files.

## Download integrity

Both download paths (the app and scripts/download-model.ps1) pin the upstream release:

- Size: 487601967 bytes.
- SHA-256: 1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b, the LFS object id published by Hugging Face for this file. These values live in crates/avc-speech/src/model_download.rs and scripts/download-model.ps1 and must be updated together if upstream republishes the model.

Downloads stream to a temporary file in the models directory with progress shown. The app offers a Cancel download button; the script is cancelled with Ctrl+C. A download is installed only after its size and (when pinned) SHA-256 checksum validate, then it is moved into place atomically. A cancelled, interrupted or invalid download removes the temporary file and preserves any existing model unchanged. Restart AVC after a successful download to enable voice input.

## Storage

Default model location:

%LOCALAPPDATA%\AdvancedVoiceControl\models\ggml-small.bin

Override it with AVC_WHISPER_MODEL if you need to use another compatible file. Do not commit model weights to Git.

## Privacy

The local recognizer does not upload audio. If an AI provider is enabled, only the recognised text and the restricted intent prompt are sent to the configured endpoint. Do not enable a cloud provider if your transcript may contain information you do not want to share.

## Performance

The small model is the default balance for initial testing. Larger models can improve recognition at the cost of memory, download size and latency. CPU is the baseline; GPU acceleration is a future optimisation and is not assumed by the current build.
