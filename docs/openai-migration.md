# OpenAI Realtime API Migration Guide

The Inworld Realtime API provides compatibility with OpenAI's Realtime API, enabling migration with minimal code changes.

## What Stays the Same

- **Event types**: `session.update`, `conversation.item.create`, `response.create`, and other event structures remain unchanged
- **Session configuration**: Instructions, audio settings, tools, and other options stay consistent
- **Client-server event formats**: Bidirectional streaming audio with built-in interruption management
- **Function calling**: Same tool definition and invocation patterns

## What Changes

### Endpoint URLs

**WebSocket:**

| Platform | Endpoint |
|----------|----------|
| OpenAI | `wss://api.openai.com/v1/realtime?model=...` |
| Inworld | `wss://api.inworld.ai/api/v1/realtime/session?key=<session-id>&protocol=realtime` |

**WebRTC SDP:**

| Platform | Endpoint |
|----------|----------|
| OpenAI | `https://api.openai.com/v1/realtime/sessions` |
| Inworld | `https://api.inworld.ai/v1/realtime/calls` |

### Session ID Requirement

You must obtain a session ID from your Inworld application before connecting. Pass it as the `key` query parameter for WebSocket connections.

### New Capabilities

**Router Integration**: Inworld's router system allows you to have a single voice agent dynamically handle many different user cohorts. Configure via `inworld/<routerId>` as the model parameter.

**Voice Customization**: Custom voices are supported and configurable with a `session.update` event:

```json
{
  "type": "session.update",
  "session": {
    "audio": {
      "output": {
        "voice": "Olivia"
      }
    }
  }
}
```

## Migration Steps

1. **Update endpoint URLs** from OpenAI to Inworld (see table above)
2. **Obtain a session ID** from your Inworld application
3. **Update authentication** to use Inworld API key (Basic auth for server-side, JWT for client-side)
4. **Optionally** configure router and custom voice settings
5. **Test** — event structures are compatible, so existing message handling should work

## Additional Resources

See the WebSocket API reference for complete event schemas and specifications.
