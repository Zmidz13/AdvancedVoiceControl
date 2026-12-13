# Roadmap

This roadmap describes intended work, not a promise that every item is already implemented. Feature status is updated as code and tests land.

## 0.1 — Native foundation

- [x] Rust workspace and typed action model
- [x] Local-first command parser (PT-PT, EN, ES)
- [x] Right-Ctrl push-to-talk with microphone-open/close lifecycle
- [x] Local Whisper transcription with downloadable GGML model
- [x] Optional OpenAI-compatible structured intent provider
- [x] Windows executor for supported, common desktop actions
- [x] Cancellation, action budgets and risk-based confirmation
- [x] Persistent settings for microphone, language, threads, AI provider, browser and action budget
- [ ] Desktop interface, logs and accessibility review
- [x] Local Windows checks, tests, security policy and contributor docs

## 0.2 — Context-aware desktop agent

- [ ] Foreground-window and accessibility-tree context
- [x] Active-window capture with privacy-aware preview
- [ ] Extend the primary-display grid to multiple monitors and labelled controls
- [ ] Goal checks after each UI action; application-scope preservation
- [ ] Multi-turn task history and recovery across sessions
- [ ] Verify named tab support across Brave, Chrome, Edge and Firefox

## 0.3 — Productivity integrations

- [ ] File and folder workflows with path-scope controls
- [ ] Word, Excel and PowerPoint workflows
- [ ] WhatsApp Web workflows with send confirmation
- [ ] Media controls and richer keyboard/mouse actions
- [ ] Custom commands and a documented plugin interface

## 0.4 — Secure remote control

- [ ] LAN-only remote server, disabled by default
- [ ] Device pairing and short-lived authentication tokens
- [ ] Mobile-friendly web client
- [ ] WebSocket status and command events
- [ ] Rate limits, origin checks, audit events and revocation

## 1.0 — Public release

- [ ] Signed Windows installer and reproducible release pipeline
- [ ] Rollback-safe updates and signature validation
- [ ] Crash-safe settings migration
- [ ] End-to-end test matrix on supported Windows versions
- [ ] Accessibility review and translated documentation
- [ ] Plugin SDK stability and compatibility policy

## Project health

The project will publish release notes, supported Windows versions, known limitations and test evidence. Features will not be advertised as complete solely because they appear in this roadmap.
