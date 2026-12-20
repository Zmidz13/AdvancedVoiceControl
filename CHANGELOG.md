# Changelog

All notable changes to AdvancedVoiceControl are documented here.

## [Unreleased]

### Added
- Repeatable Windows end-to-end tests for push-to-talk and cancellation using a fake audio source. The tests verify that only Right Ctrl starts capture, that release closes the session, that Stop cancels continuous scrolling and pending plans, and that the microphone stays closed when no model is installed. They run in CI without a microphone and do not record real audio. See `docs/development.md` for the manual Windows checks that remain necessary.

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
