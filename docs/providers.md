# Provider configuration

Open Definições → Inteligência artificial. Select a preset or enter an HTTPS endpoint and the model ID available to your account. Local HTTP is limited to loopback. Save the key for that exact base URL in Windows Credential Manager. Optionally test the connection (may incur charges), enable AI and save settings. A test requests a plan without executing it. Key changes reload the active provider. Saving a different model or provider clears pending context.

| Preset | Protocol | Requirements |
| --- | --- | --- |
| OpenAI, DeepSeek, OpenRouter | Chat Completions | Remote account, suitable model, possible usage fees |
| Gemini | OpenAI-compatible endpoint | Remote account and compatible model |
| Anthropic | Messages at the preset endpoint | Remote account and compatible model |
| Ollama, LM Studio | Chat Completions on loopback | Running server and installed model, optional key |
| Custom | Chat Completions | Trusted endpoint and model that can return structured JSON |

The suggested model IDs are editable examples. A local HTTP test covers the compatible request, response parsing and interruption during a stalled request. No live vendor certification is claimed. Provider-specific options, retired model IDs or incompatible token settings can cause rejection. The desktop does not load .env. Secrets are scoped to a URL. Never share real keys in issue reports.

## Picking a model

Open Settings → AI. A preset loads its model catalogue in the background using the saved key for that exact address. This metadata request can happen while inference is disabled. Save a new key to retry. Use Refresh for a custom address. Search by model ID or enter one manually if the service lacks a catalogue. Services may also list models incompatible with Chat Completions. AVC reads input capabilities where available and recognises selected known models. Unknown capability requires checking your provider's documentation.

## One image per approval

Enable interpretation and image requests, then save. Changing model or provider clears the image preference in the editor. Ask a question with the relevant window in front using the shortcut. A typed request usually targets AVC itself. The first request sends text and application context. If the provider requests visual context, AVC checks the foreground window, captures that window locally and displays the destination and a preview. Cancel, press Escape or wait 60 seconds to decline. Sending permits one additional request with a PNG up to 1600 × 1200. Both requests may be billable.

Review sensitive data before sending. The provider's retention terms apply once sent. AVC keeps the capture in memory only. Protected or accelerated windows can return blank or incomplete images. A visual response may answer or ask for clarification. Direct actions from that response are rejected. Use F12 to cancel a pending question before issuing a separate command.

![Model search with the DeepSeek preset](images/catalog.png)
