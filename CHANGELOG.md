# Changelog

All notable changes to AdvancedVoiceControl are documented here.

## [Unreleased]

### Added
- Model download with progress and cancellation in Settings, plus a verified PowerShell download script: downloads stream to a temporary file, are checked against the pinned upstream size and SHA-256 checksum for ggml-small.bin from ggerganov/whisper.cpp (MIT), and are moved into the models directory only after validation, preserving any existing model on failure.

## [0.1.0-alpha.1] - 2026-12-13

### Added
- Independent Rust workspace split into core, Windows platform, speech, provider and desktop crates.
- Native Windows desktop shell with a clean, light visual design.
- Right-Ctrl push-to-talk with microphone capture only while the key is held; voice capture is disabled when the local model is missing.
- Local Whisper.cpp transcription through a GGML model.
- Local-first PT-PT, English and Spanish command routing for the initial supported command set.
- Optional OpenAI-compatible structured-intent provider, disabled by default.
- Allowlisted Windows app launch/close, system volume, browser shortcuts, scrolling and pointer movement.
- Cancellation, action limits, high-impact confirmation previews and explicit failures for unsupported actions.
- Apache-2.0 licensing, security and contribution guidance, CI workflow, issue templates and community roadmap.
- First Windows x64 alpha package.

### Known limitations
- Text injection, screen-aware targeting, Office/WhatsApp workflows, remote control, plugin SDK, GPU acceleration and auto-update are not implemented yet.
- The local Whisper model is downloaded separately and is not included in the repository or release archive.
