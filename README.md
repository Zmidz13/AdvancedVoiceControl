<div align="center">
  <img src="assets/brand/mark.svg" width="104" alt="AdvancedVoiceControl mark" />
  <h1>AdvancedVoiceControl</h1>
  <p><strong>Your voice. Your desktop. Your rules.</strong></p>
  <p>A privacy-first, Rust-native voice and desktop automation agent for Windows.</p>
  <p>
    <a href="https://github.com/Zmidz13/AdvancedVoiceControl/actions/workflows/ci.yml"><img src="https://github.com/Zmidz13/AdvancedVoiceControl/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="Apache 2.0" /></a>
    <img src="https://img.shields.io/badge/language-Rust-orange.svg" alt="Rust" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4.svg" alt="Windows" />
  </p>
</div>

---

AdvancedVoiceControl (AVC) turns natural speech into carefully validated desktop actions. It is designed to feel immediate and native, keep routine commands local, and give the user explicit control over what the agent can do.

> **Status:** early development. The first public milestone focuses on the Windows desktop, push-to-talk, local speech recognition, deterministic commands and a guarded AI fallback. Integrations and remote control are being built in public; see the [roadmap](ROADMAP.md).

## Why AVC?

- **Local first.** Common commands are resolved on-device before an AI provider is contacted.
- **Push-to-talk by design.** Right Ctrl is the default trigger. The microphone is opened only while the key is held and closed on release.
- **Private by default.** Audio is not uploaded by the local transcription path. Telemetry, crash uploads and audio retention are off by default.
- **Predictable actions.** The model proposes a typed action plan; the native executor validates it against an allowlist. It never receives an unrestricted shell.
- **Interruptible.** “Stop” cancels the current plan and continuous actions observe cancellation.
- **Provider choice.** An optional OpenAI-compatible endpoint can provide natural-language interpretation. No provider is required for local commands.
- **Built for extension.** A modular Rust workspace separates intent, providers, speech, Windows integration and desktop UI.

## Current implementation status

| Capability | Status |
|---|---|
| Native Windows desktop shell with a minimal, Apple-inspired visual language | Implemented (early UI) |
| Local-first command routing with PT-PT, English and Spanish aliases | Implemented (initial command set) |
| Right-Ctrl push-to-talk and microphone open/close lifecycle | Implemented; hardware validation still needed |
| Offline Whisper transcription | Implemented; requires a compatible local GGML model |
| Optional OpenAI-compatible structured-intent provider | Implemented; disabled by default |
| Allowlisted Windows app launch, volume, browser shortcuts, scrolling and pointer movement | Implemented (limited allowlist) |
| Cancellation, action budgets and high-impact confirmation policy | Implemented in the core pipeline |
| Screen-aware numbered target grid and accessibility-tree targeting | Planned |
| Rich browser context and reliable tab selection by page title | Planned |
| Word, Excel, PowerPoint, WhatsApp and scoped file workflows | Planned |
| Authenticated mobile remote control over local network | Planned |
| Plugin SDK, signed installer, auto-update and release channel | Planned |

Text injection, screenshot-based targeting, Office/WhatsApp workflows and remote control are not available in this initial build. Unsupported actions fail explicitly rather than reporting a false success. See the [roadmap](ROADMAP.md) for the next milestones.

## Quick start

### Requirements

- Windows 10/11, 64-bit.
- Rust stable (the workspace uses edition 2024).
- Visual Studio Build Tools with the **Desktop development with C++** workload and Windows SDK.
- CMake and LLVM/Clang with libclang available (required by the native Whisper runtime and Rust bindings). The default local build configuration expects `C:\Program Files\LLVM\bin`; set `LIBCLANG_PATH` if LLVM is installed elsewhere.
- A microphone. A discrete GPU is optional; CPU transcription is the baseline.

### Build and run

~~~powershell
git clone https://github.com/Zmidz13/AdvancedVoiceControl.git
cd AdvancedVoiceControl
cargo build --release
cargo run -p avc-desktop
~~~

On first launch, AVC creates its per-user configuration and data directories. When the model is missing you can download it from Settings (progress shown, cancellable, verified against the upstream size and SHA-256 checksum before it is installed), or run scripts/download-model.ps1 in PowerShell (Ctrl+C cancels). Both paths fetch ggml-small.bin from the ggerganov/whisper.cpp project on Hugging Face (MIT licence) into %LOCALAPPDATA%\AdvancedVoiceControl\models\ggml-small.bin, downloading to a temporary file first so an existing model is preserved if a download fails. The model weights are not committed to this repository. Restart AVC after the download; push-to-talk stays disabled while the model is missing. See [speech models](docs/speech-models.md).

### Optional AI provider

Copy .env.example to .env for local development and set your own key:

~~~dotenv
AVC_API_KEY=your-key
AVC_API_BASE_URL=https://api.deepseek.com
AVC_MODEL=deepseek-chat
~~~

Never commit .env. For a development checkout, keep it in the repository root (it is git-ignored). For an installed app, place it at %LOCALAPPDATA%\AdvancedVoiceControl\.env. Then set ai.enabled = true in %LOCALAPPDATA%\AdvancedVoiceControl\config\settings.toml. The application works without an API key; AI interpretation is disabled until explicitly configured. The provider receives the transcript and a restricted action schema, not raw microphone audio. External search tools are not exposed to the model.

## Voice controls

| Input | Behaviour |
|---|---|
| Hold **Right Ctrl** | Open microphone and capture speech |
| Release **Right Ctrl** | Close microphone and transcribe the captured utterance |
| Say **“stop”** / **“para”** | Request cancellation of the current task |
| Type a command | Run the same intent pipeline without recording audio |

The left Ctrl key does not activate push-to-talk. The selected microphone and key binding will be configurable in a later milestone.

## Safety model

AVC treats language-model output as untrusted input. The model cannot execute arbitrary code, invoke PowerShell, or access the filesystem directly. It can only propose actions in the typed schema. The application validates every action, enforces per-plan limits, checks cancellation between steps and requests explicit confirmation for high-impact actions such as closing an application or browser tab. The confirmation view shows the exact typed action before it runs. If an action is unsupported or ambiguous, it fails closed instead of pretending it succeeded.

Read the [security model](docs/security-model.md) before enabling desktop automation on a machine containing sensitive data.

## Architecture

~~~text
Microphone (Right Ctrl only) ──> Audio capture ──> Local Whisper STT
                                                        |
Typed command ------------------------------------------|
                                                        v
                                            Local command router
                                                        | unknown intent
                                                        v
                                         Optional AI intent provider
                                                        | typed JSON plan
                                                        v
                                           Policy + action validator
                                                        |
                                                        v
                                         Windows native executor
                                                        |
                                                        v
                                          Result, audit event, UI
~~~

The workspace is split into focused crates:

- avc-core — commands, typed plans, cancellation and safety policy.
- avc-provider — optional OpenAI-compatible intent provider.
- avc-speech — microphone capture, push-to-talk and Whisper adapter.
- avc-platform-windows — native Windows actions and foreground context.
- avc-desktop — the desktop application and user interface.

More detail: [architecture](docs/architecture.md), [commands](docs/command-reference.md), [providers](docs/providers.md). The Portuguese (Portugal) overview is available in [README.pt-PT.md](README.pt-PT.md).

## Development

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
~~~

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow and [ROADMAP.md](ROADMAP.md) for priorities. Issues and pull requests are welcome; please discuss large changes before investing in them.

## Open source

Licensed under **Apache-2.0**. Contributions are welcome under the same license. Please read the [Code of Conduct](CODE_OF_CONDUCT.md) and [Security Policy](SECURITY.md).

## Project principles

1. The user stays in control; the agent is an assistant, not an unattended operator.
2. Local processing is preferred whenever quality and latency are acceptable.
3. Permissions are explicit, narrow and revocable.
4. A plan is not a result; success must be verified by the executor.
5. Accessibility and internationalisation are core requirements, not add-ons.
6. No telemetry or audio retention without opt-in.

---

<div align="center">
  <sub>Built in public by the AdvancedVoiceControl community.</sub>
</div>
