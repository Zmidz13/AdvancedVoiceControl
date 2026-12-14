# AdvancedVoiceControl

A local-first Windows voice-control assistant written in Rust. Speak a short command or type it. Common actions run locally, and optional AI interpretation is disabled by default. The project aims to make everyday desktop interaction easier for people who prefer voice input or have difficulty using a keyboard and mouse. This is an early alpha, not a certified assistive technology or a substitute for established accessibility tools.

[Download the Windows x64 alpha](https://github.com/Zmidz13/AdvancedVoiceControl/releases/tag/v0.1.0-alpha.4) · [Português de Portugal](README.pt-PT.md) · [Command reference](docs/command-reference.md)

![AdvancedVoiceControl overview in Portuguese](docs/images/overview.png)

## First launch

1. On Windows 10 or 11 x64, run the **Setup** executable or extract the **Portable** ZIP and open AdvancedVoiceControl.exe. Both builds are unsigned. Compare the download with SHA256SUMS.txt. Install the [Microsoft C++ runtime for x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) if required.
2. Select **Definições**. Switch between Portuguese, English and Spanish or download French and German interface packs. Some activity messages remain in Portuguese. Choose a microphone and use the five-second level test.
3. Choose a Whisper model and press **Transferir**. Tiny is the smallest download. Small uses more memory. Choose the installed model, save and restart. You can already type commands without a model.
4. Hold **Right Ctrl**, speak, then release. Try “volume up” or “open notepad”. Say “stop” or press **F12** to interrupt. Voice cancellation needs transcription time. Prefer the emergency key during a long operation.

## Try a window command

With a disposable window active, hold Right Ctrl, say “minimize window” and release. To target a particular app, try “maximize Brave”. “Close Brave” asks for confirmation and targets one window. With several Brave windows open, bring the intended one to the front first. Use the shortcut again to answer “yes” or “no”. F12 cancels.

Search **Commands** for 104 examples in Portuguese, English or Spanish. Try “show numbers” to label accessible buttons or “show grid”, “zoom cell 3” and “click number 5” for a direct primary-screen click. Grid clicks are immediate. Test on a harmless window.

[Window controls and feature coverage](docs/desktop-coverage.md) · [Local test results](docs/qa.md) · [Release validation checklist](docs/release-validation.md)

## Make it yours

- **Voice and shortcuts** lets you change the key and enable continuous local listening. Say the wake phrase and request together, for example “Olá Atlas, aumenta o volume”. F12 suspends listening. For Portuguese, see the optional [INESC-ID setup](docs/speech-models.md).
- **Commands** lets you save favourites and alternate phrases. Choose a corner and duration for the floating indicator in Preferences. A check means completed or dispatched as labelled. A cross indicates an error. Answer a question with the next shortcut recording or in the reply field.
- **AI** loads a searchable model list from the selected preset. Choose a compatible model and opt into image requests to let it ask for extra context. Review the active window and destination each time before sending. Image interpretation can answer or ask a question. It cannot execute actions directly.

Use Settings to activate AI or test a provider. The connection test sends a short sample prompt and can incur charges. [Provider setup and test coverage](docs/providers.md).

## Scope and limits

- Whisper runs locally after installation. Audio stays in memory. An enabled AI service can receive unrecognised commands, active application names and clarification context. Opting into AI-first also sends ordinary commands to the configured endpoint and may incur costs.
- Closing a tab or an app requires confirmation. Reply “yes” or “no” without changing focus. Tab operations use accessible titles and can refuse ambiguous or unavailable targets. Titles are not proof of domain ownership.
- Say “show grid” then “click number 3” to request a click in the top-right cell on the primary display. The grid expires after 30 seconds. Use it only with safe targets. Clicks have no undo.
- Single-line dictation asks for confirmation. There is no dedicated messaging, file deletion or arbitrary script tool. Confirmed shortcuts such as Enter or Delete can still send or delete content in the focused app. Some actions report dispatch only. The history is session-only.
- Both packages store data under %LOCALAPPDATA%\AdvancedVoiceControl. To upgrade, exit AVC and rerun Setup or replace the extracted files. Uninstall preserves settings, models and saved credentials. Remove keys in Settings before uninstalling and remove the data directory separately if no longer needed.

[Dark theme](docs/images/dark.png) · [Settings](docs/images/settings.png) · [Limitations and QA](docs/qa.md)

## Development

Use Windows x64, stable Rust MSVC, Visual Studio C++ Build Tools, CMake and LLVM with libclang. Run from the repository root.

~~~powershell
./scripts/check.ps1 -Offline # after fetching dependencies
cargo run -p avc-desktop
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --release --locked
~~~

For packaging use PowerShell 7, Inno Setup 6 and scripts/package.ps1. Set its Target parameter to a writable directory outside your profile. Use a clean staging directory.

[Architecture](docs/architecture.md) · [Speech](docs/speech-models.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md)

Available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
