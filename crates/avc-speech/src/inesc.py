"""Isolated local CTranslate2 bridge. Input is framed mono 16 kHz float32 PCM."""
import os
import sys
import struct
from pathlib import Path

os.environ["HF_HUB_OFFLINE"] = "1"
os.environ["HF_HUB_DISABLE_TELEMETRY"] = "1"
root = Path(sys.prefix) / "Lib/site-packages/nvidia"
paths = [p for p in (root / "cublas/bin", root / "cudnn/bin", root / "cuda_runtime/bin") if p.is_dir()]
handles = [os.add_dll_directory(str(p)) for p in paths]
os.environ["PATH"] = os.pathsep.join(map(str, paths + [os.environ["PATH"]]))
import numpy as np
from faster_whisper import WhisperModel

def load(device):
    return WhisperModel(sys.argv[1], device=device,
                        compute_type="int8_float16" if device=="cuda" else "int8",
                        cpu_threads=int(sys.argv[2]), local_files_only=True)

def transcribe(audio):
    segments, _ = model.transcribe(audio, language="pt", beam_size=1, vad_filter=True,
        condition_on_previous_text=False, temperature=0.0, vad_parameters={"min_silence_duration_ms":450})
    return " ".join(s.text.strip() for s in segments).strip()

try:
    model = load("cuda")
except (RuntimeError, ValueError, OSError):
    model = load("cpu")
stream = sys.stdin.buffer
while True:
    header = stream.read(4)
    if len(header)!=4:
        break
    length, = struct.unpack("<I",header)
    if length > 24_000_000 or length % 4:
        break
    data = stream.read(length)
    if len(data)!=length:
        break
    audio = np.frombuffer(data,dtype="<f4").copy()
    try:
        text = transcribe(audio)
    except (RuntimeError, ValueError, OSError):
        if model.model.device=="cpu":
            raise
        del model
        model = load("cpu")
        text = transcribe(audio)
    print(model.model.device+"\t"+" ".join(text.splitlines()),flush=True)
    del audio,data,text
