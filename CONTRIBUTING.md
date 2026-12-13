# Contributing to AdvancedVoiceControl

Thanks for considering a contribution. AVC is early-stage software: small, tested, clearly scoped changes are especially valuable.

## Before you start

1. Search existing issues and discussions before opening a new one.
2. For substantial features, open an issue first to agree on behaviour and boundaries.
3. Do not submit code copied from proprietary software or projects whose licence is incompatible. AVC is an independent implementation; behaviour descriptions and public interface requirements are not a source-code template.
4. Never include API keys, access tokens, personal audio, transcripts, screenshots containing private information, or machine-specific paths in commits or issue reports.

## Development setup

- Windows 10/11 x64
- Rust stable (edition 2024)
- Visual Studio Build Tools with MSVC C++ and Windows SDK
- CMake

~~~powershell
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p avc-desktop
~~~

## Pull requests

- Keep each PR focused and explain the user-visible behaviour.
- Add unit tests for command parsing, policy decisions and state transitions.
- Add Windows manual test steps for native OS actions.
- Do not silently expand permissions or add telemetry.
- Update documentation and the roadmap when behaviour or status changes.
- Use conventional commit messages where practical: feat, fix, docs, test, refactor.

## Design principles

- Prefer local deterministic handling before any network call.
- Treat model output, clipboard content, window titles and UIA text as untrusted data.
- Use typed actions and allowlists; never pass model text to a shell.
- Keep cancellation responsive and check it between actions.
- Require explicit confirmation for destructive or externally consequential actions.
- Keep platform-specific code behind a narrow trait boundary.
- Preserve accessibility and keyboard navigation in the UI.

## Licensing

By submitting a contribution, you agree that it is provided under the repository's MIT OR Apache-2.0 dual license. You retain copyright in your contribution.
