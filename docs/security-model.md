# Security model

AVC controls a desktop session and must be treated as security-sensitive software.

## Threats considered

- Prompt injection in webpages, documents, window titles and accessibility labels.
- Hallucinated or malformed model actions.
- Accidental destructive actions caused by speech recognition errors.
- Unintended microphone capture or audio retention.
- Exposure of API keys in logs, settings, crash reports or Git history.
- Remote-control endpoints exposed to untrusted networks.
- A long-running action ignoring a user cancellation request.

## Controls

### Model isolation

The model returns a typed plan. It does not run shell commands, PowerShell, scripts, arbitrary URLs or filesystem operations directly. The provider prompt is a hint, not a security boundary; validation is enforced in Rust.

### Action policy

Actions are classified by risk. Read-only and reversible actions may run directly. Destructive or externally consequential actions require explicit confirmation. Unsupported actions fail closed. Plans have action-count limits. Individual HTTP calls and helper processes have timeouts. Continuous scrolling runs until stopped.

### Microphone lifecycle

Push-to-talk is edge-triggered. Capture runs while the configured shortcut is held, during a five-second microphone test, or continuously with explicit wake phrase opt-in. No wake-word or always-listening mode is enabled by default. Audio is not persisted unless a future explicit opt-in feature is added.

### Network and secrets

Opening the AI settings can contact the selected preset to list models. Inference requires activation or a manual connection test. See [visual consent](providers.md) for the separate one-image permission. TLS is required for remote provider requests. The desktop stores keys in Windows Credential Manager. Do not commit credentials. Remote control is disabled by default and will bind to loopback unless the user explicitly pairs a LAN device.

### Cancellation

Cancellation is a high-priority control path, independent of the model. Repeated actions must check the cancellation token between iterations.

## User responsibilities

Review permissions, keep Windows and dependencies updated, do not expose the remote server to the public internet, and review confirmations before approving actions that send messages, delete data, or alter system state.

## Desktop boundaries

A fixed Windows PowerShell helper performs UI Automation, theme changes and optional speech. The command text is compiled into the binary. Input text for speech is passed as data. The helper is stopped on cancellation or timeout. Window and accessible tab checks reduce mistakes but cannot authenticate page identity. The grid is a direct local click command with foreground checks, outside the provider schema. Avoid sensitive targets. Already dispatched OS actions cannot be undone by cancellation.
