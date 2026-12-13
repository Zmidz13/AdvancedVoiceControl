# Architecture

AdvancedVoiceControl is a native Rust application organised around explicit boundaries. Platform integration, speech recognition and AI providers are adapters; the core owns intent validation, policy and execution flow.

## Data flow

1. A text command or push-to-talk utterance enters the input layer.
2. Audio is captured only during the configured push-to-talk interval.
3. Local speech recognition converts the recording to text.
4. The local parser handles deterministic commands without network access.
5. An optional provider interprets only unresolved requests and returns a typed action plan.
6. The core validates the plan, applies risk policy and checks action budgets.
7. A platform executor performs one action at a time, checking cancellation between steps.
8. The result is recorded in the local activity log and shown in the desktop UI.

## Workspace boundaries

- avc-core: platform-independent action types, parsing, safety policy and cancellation.
- avc-provider: network adapters for structured intent interpretation.
- avc-speech: audio input and local transcription adapters.
- avc-platform-windows: Win32, UI Automation and Windows process/window operations.
- avc-desktop: user interface, application lifecycle and worker orchestration.

## Important invariants

- The AI provider never receives an executor handle or arbitrary tool access.
- Model output is deserialised into a closed action enum; unknown actions are rejected.
- The local parser runs before the provider.
- The target application is part of execution context and should not change implicitly.
- A cancellation signal is checked before and after each action and inside repeated actions.
- A completed action must return evidence from the executor; model text alone is not evidence.
- Settings and secrets live outside the repository in per-user application data.

## Extension points

Provider adapters implement a narrow intent-provider interface. Platform adapters implement the action-executor interface. Future plugins will declare a manifest, requested capabilities and typed input/output schemas. Plugins will not inherit unrestricted access to the host process.
