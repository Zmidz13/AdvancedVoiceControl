# Repository maintenance guide

AdvancedVoiceControl is an early-stage, Windows x64, local-first Rust voice-control project. The README, SECURITY.md and docs/desktop-coverage.md describe the supported scope. Do not promise accessibility compliance, verified actions, provider support or real-world adoption without evidence.

## Work and validation

- Keep changes small, typed and consistent with CONTRIBUTING.md.
- Use Windows 10/11 x64, Rust MSVC, Visual Studio C++ Build Tools, CMake and LLVM/libclang.
- Run `./scripts/check.ps1` (or `-Offline` when dependencies are cached). Add `-Release` for a release build.
- Default tests must not require microphones, API keys, personal browser profiles or paid providers.
- Record the actual commands, platform, results, skipped checks and remaining limitations in the PR. Never report unexecuted tests as passed.
- Native integration tests must use disposable windows and profiles; do not touch the user's live applications without explicit consent.

## Security and privacy

- Keep model output untrusted, typed and allowlisted. Never expose a shell or arbitrary code execution to a model.
- Preserve the original window identity; reject ambiguity and stale context. Confirm sensitive actions and respect cancellation.
- Distinguish dispatched input from verified results. Do not retry an uncertain action automatically.
- Default to local speech and parsing; document any new outbound data, and require explicit consent for visual context.
- Never commit API keys, personal audio, transcripts or private screenshots. Report vulnerabilities through SECURITY.md.
- Do not introduce CI workflows or change release signing without discussing build infrastructure and permissions with the maintainer.

## Review and release

- Update affected documentation and tests with behavior changes.
- Keep the roadmap explicit about what is implemented versus planned.
- Release only after platform checks and artifact verification; do not tag or publish binaries automatically.
