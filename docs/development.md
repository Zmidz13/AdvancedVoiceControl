# Development notes

## Build prerequisites

Windows 10/11 x64, Rust stable, MSVC Build Tools with Windows SDK and CMake. The Whisper C++ runtime is compiled as a native dependency.

## Useful commands

~~~powershell
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build -p avc-desktop
cargo run -p avc-desktop
~~~

## Local configuration

The application stores settings, models and logs in the user's local application-data directory. .env is intended only for local development. Do not commit machine-specific settings or credentials.

## Test philosophy

Pure parsing and policy logic must have unit tests. Native OS actions should be isolated behind interfaces so most tests can run without changing the desktop. End-to-end Windows checks should document the OS version, action, expected effect and actual result.

## Automated end-to-end tests (Windows CI)

The `e2e`-filtered tests run on the Windows CI runner as part of `cargo test --workspace --all-features` (see `.github/workflows/ci.yml`). They use a fake audio source and a fake executor, so CI needs no microphone, installs no keyboard hook, records no real user audio, and uploads nothing.

Run them locally with:

~~~powershell
cargo test --workspace --all-features e2e
~~~

Covered behaviour:

- Only Right Ctrl starts a capture session; Left Ctrl, other keys and key auto-repeat do not (`crates/avc-speech/tests/ptt_e2e.rs`).
- Releasing Right Ctrl closes the capture session and returns the captured samples; releasing Left Ctrl does not close it.
- A failed session start is reported as an error and a later press retries.
- The microphone is not opened when no Whisper model is installed: the runtime only starts push-to-talk when a model loaded successfully (`spawn_right_control_listener_if_ready` in `avc-speech`).
- Stop cancels continuous scrolling and stops multi-action plans between steps (`crates/avc-core/tests/cancellation_e2e.rs`).
- Stop discards a pending (unconfirmed) plan and any pending follow-up question (`apps/desktop/src/runtime.rs` tests).

## Manual Windows checks

Automated tests cannot open a real microphone or press real keys on a CI runner. Before a release, run these steps on Windows 10/11 x64 and record the OS version and result:

1. Without a model in `%LOCALAPPDATA%\AdvancedVoiceControl\models`, start AVC and hold Right Ctrl. Expected: status says push-to-talk is disabled, the microphone indicator stays off, and no capture starts.
2. Install `ggml-small.bin` (see `scripts/download-model.ps1`), restart AVC, and hold Right Ctrl. Expected: microphone opens and the UI shows listening.
3. While holding Right Ctrl, also press and release Left Ctrl. Expected: capture continues.
4. Release Right Ctrl. Expected: microphone closes, the utterance is transcribed, and the command runs or fails explicitly.
5. Start continuous scrolling by voice or typed command, then use Stop (button or saying "stop"). Expected: scrolling stops promptly, the status shows cancellation, and no further steps run.
6. Trigger a high-impact action that needs confirmation, then press Stop instead of confirming. Expected: the confirmation is cleared and confirming afterwards does nothing.
