# Security Policy

## Supported versions

Security fixes are applied to the latest development branch. No stable release has been declared yet.

## Reporting a vulnerability

Please do not publish exploitable vulnerabilities in a public issue. Use GitHub's **Report a vulnerability** option on this repository (Security tab) when available. If private vulnerability reporting is unavailable, contact the maintainer through the public GitHub profile and request a private reporting channel. Include the affected version/commit, impact, reproduction steps and a suggested mitigation where possible.

Please allow reasonable time for investigation and a coordinated fix before public disclosure.

## Security boundaries

AVC can interact with a user's desktop. Treat it as privileged software:

- Never run the application elevated unless a specific feature requires it.
- The current alpha has no remote control listener. Any future remote service must be disabled by default, authenticated and restricted to a trusted network.
- Do not put provider keys in source files, screenshots, logs or issue reports.
- AI output is untrusted. Only typed, allowlisted actions may reach an executor.
- Destructive actions must require explicit user confirmation.
- Push-to-talk capture ends on release. Continuous listening requires opt-in and must stop on emergency cancellation.
- Audio is held in memory during local recognition. Do not retain raw audio or transcripts by default. The application writes local diagnostic logs; these are not evidence of remote telemetry. Do not share logs without redacting personal data. See [provider configuration](docs/providers.md) for optional outbound requests.

## Scope

This policy covers the AdvancedVoiceControl repository and official release artefacts. It does not cover third-party dependencies or unofficial builds, although reports about relevant upstream vulnerabilities are welcome.
