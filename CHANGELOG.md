# Changelog

All notable changes to AdvancedVoiceControl are documented here.

## [Unreleased]

## [0.1.0-alpha.4] - 2026-12-13

- Control individual windows by name or by focus. Closing requires confirmation and never kills the process. Fix Portuguese speech recognitions such as “fechar breve” in application commands.
- Search 104 desktop examples, including browser, media, keyboard, Explorer and Office shortcuts. Use “show numbers” to label accessible buttons or “zoom cell 3” to refine the grid.
- Choose local-first or optional AI-first routing. Saved provider changes take effect immediately. Remote interpretation can incur charges. Explicit one-line dictation asks for confirmation.

## [0.1.0-alpha.3] - 2026-12-13

- Choose a shortcut or an optional wake phrase. Continuous local listening starts only if enabled. Use F12 to stop.
- Search commands, save aliases and favourites, and customise the floating microphone and completion indicator. Reply to a clarification with your next command.
- Download French or German alongside built-in Portuguese, English and Spanish. Some messages still use Portuguese. European Portuguese INESC-ID requires [separate setup](https://github.com/Zmidz13/AdvancedVoiceControl/blob/v0.1.0-alpha.3/docs/speech-models.md).
- Browse models from your provider. Opt into visual context to preview the active window and approve each image individually. The visual response cannot directly execute actions.

Both packages are unsigned. Compare SHA-256 before running. Speech weights, optional Python dependencies and API credentials are excluded. Remote inference and connection tests can incur charges. The model selector contacts the selected service even when inference is off. Tested locally on Windows x64 with 42 automated checks, synthetic Portuguese audio and a loopback vision service. Real microphone accuracy and cloud image interpretation still need testing.

## [0.1.0-alpha.2] - 2026-12-13

- Added per-user Windows Setup, portable ZIP and SHA-256 checksums.
- Added resumable, hash-checked Whisper downloads, microphone meter, configurable shortcuts and F12 stop.
- Moved desktop API credentials to Windows Credential Manager. Re-enter old keys in Settings.
- Added provider presets, local connection checks, optional Windows speech and follow-up controls.
- Added a floating response window, a 3×3 grid, guarded named tab operations and Windows theme preferences.
- Fixed accidental active-tab fallback for the X command. Cancellation interrupts transcription, HTTP planning and controlled automation helpers.
- Added a dark palette, partial English and Spanish navigation and a choice of MIT or Apache-2.0.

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
