# Speech models

AVC uses the whisper.cpp runtime through the Rust whisper-rs adapter. The speech path is local: audio is captured during push-to-talk or the five-second level test, resampled to mono 16 kHz, transcribed on-device and then discarded from memory after the request lifecycle.

## Default model

The default configuration expects ggml-small.bin from the ggerganov/whisper.cpp model repository. The weights are not included in the repository. Use Settings to download Tiny, Base or Small. The downloader checks the expected byte length and SHA-256 before renaming a partial file. A server ignoring Range causes a fresh download.

The GGML format is specific to whisper.cpp. Faster-Whisper/CTranslate2 model folders and ONNX/PyTorch checkpoints cannot be renamed and loaded as GGML files.

## Storage

Default model location:

%LOCALAPPDATA%\AdvancedVoiceControl\models\ggml-small.bin

Override it with AVC_WHISPER_MODEL if you need to use another compatible file. Do not commit model weights to Git.

## Privacy

The local recognizer does not upload audio. If an AI provider is enabled, only the recognised text and the restricted intent prompt are sent to the configured endpoint. Do not enable a cloud provider if your transcript may contain information you do not want to share.

## Performance

The small model is the default balance for initial testing. Larger models can improve recognition at the cost of memory, download size and latency. CPU is the baseline; GPU acceleration is a future optimisation and is not assumed by the current build.
