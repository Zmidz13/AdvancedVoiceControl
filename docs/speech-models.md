# Speech models

AVC uses the whisper.cpp runtime through the Rust whisper-rs adapter. The speech path is local: audio is captured during push-to-talk, during the five-second level test or during explicitly enabled hands-free listening, resampled to mono 16 kHz, transcribed on-device and then discarded from memory after the request lifecycle.

## Default model

The default configuration expects ggml-small.bin from the ggerganov/whisper.cpp model repository. The weights are not included in the repository. Use Settings to download Tiny, Base or Small. The downloader checks the expected byte length and SHA-256 before renaming a partial file. A server ignoring Range causes a fresh download.

The GGML format is specific to whisper.cpp. Faster-Whisper/CTranslate2 model folders and ONNX/PyTorch checkpoints cannot be renamed and loaded as GGML files.

## Storage

Default model location:

%LOCALAPPDATA%\AdvancedVoiceControl\models\ggml-small.bin

Override it with AVC_WHISPER_MODEL if you need to use another compatible file. Do not commit model weights to Git.

## Privacy

The local recognizer does not upload audio. If an AI provider is enabled, the service may receive text, application context and any explicitly approved image. Do not enable a cloud provider if your transcript may contain information you do not want to share.

## Performance

The small model is the default balance for initial testing. Larger models can improve recognition at the cost of memory, download size and latency. The built-in GGML path runs on CPU.

## Optional European Portuguese model

The [CTranslate2 conversion](https://huggingface.co/rnribeiro/faster-whisper-large-v3-ft) of [INESC-ID WhisperLv3-FT](https://huggingface.co/inesc-id/WhisperLv3-FT) is separate from the built-in GGML downloads. Review model terms and allow space for the weights and Python dependencies. Use Python 3.12 with the default Hugging Face cache on Windows.

~~~powershell
$venv = "$env:LOCALAPPDATA\AdvancedVoiceControl\inesc"
py -3.12 -m venv $venv
$python = "$venv\Scripts\python.exe"
& $python -m pip install faster-whisper==1.2.1 ctranslate2==4.9.3
& $python -c "from huggingface_hub import snapshot_download; snapshot_download('rnribeiro/faster-whisper-large-v3-ft', revision='f8de19439c8c10134c87dc9b4eb75f963985a35f')"
~~~

For compatible NVIDIA systems the optional libraries tested here were nvidia-cublas-cu12==12.6.4.1 and nvidia-cudnn-cu12==9.5.1.17 installed into that environment. Restart AVC, select INESC-ID in Models, save and restart. The worker starts on first transcription, tries CUDA then CPU and receives audio through an anonymous pipe. It uses Portuguese regardless of interface language. Select a multilingual GGML model for other languages.
