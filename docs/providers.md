# AI providers

AVC supports an optional OpenAI-compatible chat-completions endpoint for natural-language intent interpretation.

## Configuration

Set AVC_API_KEY, AVC_API_BASE_URL and AVC_MODEL in the local environment. A DeepSeek-compatible example is included in .env.example. The endpoint must use HTTPS except for an explicitly configured local development endpoint.

## Data sent

The provider receives the recognised transcript, a small amount of relevant application context when enabled, and the allowed action schema. The provider does not receive raw microphone audio, a desktop screenshot, clipboard contents or full window contents by default.

## Restrictions

- No web-search or browser-search tool is exposed to the model.
- The model may only return a JSON intent plan using the closed action schema.
- All fields are validated locally.
- Provider output cannot override safety policy or cancellation.
- Local commands are handled before making a provider request.

## Cost control

The provider is optional. Configure a low response-token limit, avoid sending repeated context, and use local commands for routine tasks. AVC does not promise provider-specific pricing or model availability.
