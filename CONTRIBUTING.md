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
- CMake, LLVM with libclang, PowerShell 7

~~~powershell
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p avc-desktop
~~~

## First contributions

Run **./scripts/check.ps1 -Offline** after dependencies are cached. Add **-Release** for a local build. The default tests require neither cloud credentials nor a microphone. Include your results and any skipped checks in the PR.

- Translate one command in apps/desktop/src/locales/commands.tsv. Preserve the category, Portuguese source, English and Spanish columns. Use literal tabs and UTF-8. Interface labels live in interface.tsv. Check long labels at 125% scaling.
- French and German packs live in languages/. Include translation changes separately so a maintainer can pin the published revision and SHA-256 in i18n.rs. Never disable verification to make a test pass.
- Add a redacted provider catalogue fixture in crates/avc-provider/src/openai_compatible.rs. Cover unknown, text and image inputs using the local tests.
- Test keyboard navigation or wake phrase detection with synthetic input. Report locale, device class and expected versus actual behaviour without uploading recordings.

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

## Adding a desktop shortcut

Add a typed entry to crates/avc-core/src/shortcuts.rs and a corresponding row at the same position in shortcuts.tsv. The columns are identifier, group, Portuguese, English, Spanish and additional aliases separated by semicolons. Use a dash for no extra aliases. Add the Windows chord in crates/avc-platform-windows/src/shortcuts.rs. Choose a scope and cover confirmation and focus changes. The model prompt and command library derive from this catalogue. Check the locale tests before submitting.
