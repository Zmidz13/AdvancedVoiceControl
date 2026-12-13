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

Actions are classified by risk. Read-only and reversible actions may run directly. Destructive or externally consequential actions require explicit confirmation. Unsupported actions fail closed. Plans have action-count and time budgets.

### Microphone lifecycle

Push-to-talk is edge-triggered. Capture begins on Right Ctrl press and ends on release. No wake-word or always-listening mode is enabled by default. Audio is not persisted unless a future explicit opt-in feature is added.

### Network and secrets

AI networking is disabled until the user configures a provider. TLS is required for remote provider requests. Keys are read from environment variables or OS-protected storage in a later release; they must never be committed. Remote control is disabled by default and will bind to loopback unless the user explicitly pairs a LAN device.

### Cancellation

Cancellation is a high-priority control path, independent of the model. Repeated actions must check the cancellation token between iterations.

## User responsibilities

Review permissions, keep Windows and dependencies updated, do not expose the remote server to the public internet, and review confirmations before approving actions that send messages, delete data, or alter system state.
