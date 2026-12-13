# Provider configuration

Open Definições → Inteligência artificial. Select a preset or enter an HTTPS endpoint and the model ID available to your account. Local HTTP is limited to loopback. Save the key for that exact base URL in Windows Credential Manager. Test the connection, enable AI, save settings and restart. A test requests a plan without executing it. Removing a stored key requires restarting to clear an already loaded session.

| Preset | Protocol | Requirements |
| --- | --- | --- |
| OpenAI, DeepSeek, OpenRouter | Chat Completions | Remote account, suitable model, possible usage fees |
| Gemini | OpenAI-compatible endpoint | Remote account and compatible model |
| Anthropic | Messages at the preset endpoint | Remote account and compatible model |
| Ollama, LM Studio | Chat Completions on loopback | Running server and installed model, optional key |
| Custom | Chat Completions | Trusted endpoint and model that can return structured JSON |

The suggested model IDs are editable examples. A local HTTP test covers the compatible request, response parsing and interruption during a stalled request. No live vendor certification is claimed. Provider-specific options, retired model IDs or incompatible token settings can cause rejection. The desktop does not load .env. Secrets are scoped to a URL. Never share real keys in issue reports.
