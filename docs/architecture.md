# Architecture

AdvancedVoiceControl is a native Rust application organised around explicit boundaries. Platform integration, speech recognition and AI providers are adapters; the core owns intent validation, policy and execution flow.

## Data flow

1. A text command or push-to-talk utterance enters the input layer.
2. Audio is captured during the configured push-to-talk interval, during a manual level test or in opt-in continuous mode.
3. Local speech recognition converts the recording to text.
4. The local parser handles deterministic commands without network access.
5. By default an optional provider interprets unresolved requests and returns a typed action plan. The optional AI-first route tries the model before a local fallback. Stop, direct dictation, confirmation answers and grid controls have dedicated handling.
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
- The local parser runs before the provider by default. AI-first is an explicit opt-in; cancellation and direct dictation retain dedicated local handling.
- The target application is part of execution context and should not change implicitly.
- A cancellation signal is checked before and after each action and inside repeated actions.
- A completed action must return evidence from the executor; model text alone is not evidence.
- Settings and secrets live outside the repository in per-user application data.

## Extension points

Provider adapters implement a narrow intent-provider interface. Platform adapters implement the action-executor interface. Future plugins will declare a manifest, requested capabilities and typed input/output schemas. Plugins will not inherit unrestricted access to the host process.

## Runtime

The dispatcher receives keyboard, capture, transcript and UI events. A separate Whisper worker checks a generation counter to abort stale recordings. The planner and cancellable HTTP future share the engine token. A pending action keeps its original foreground context for up to 60 seconds. Clarification state is separate and session-local. The next utterance or text reply goes to the pending question, even if it matches a local command. Stop cancels it. When enabled, a screen request passes through a one-shot approval channel before an image can leave the process.

The primary-monitor grid lives in a non-activating egui viewport. Only direct commands can request a cell. The executor uses a fixed helper for tab and button operations. The helper is given the captured window handle and process ID; it checks focus and process identity before invoking UI Automation. Tab selection and tab-count checks provide limited post-action evidence. These checks reduce, but cannot eliminate, native focus and control changes between observation and invocation. Some keyboard actions remain unverified. A general observe-plan-act loop is future work.
