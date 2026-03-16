# Configuring Models

The Inworld Realtime API uses an OpenAI Realtime API-compatible event system to facilitate voice experiences. Configure sessions via `session.update` events over WebSocket or WebRTC.

## Session Configuration

Use `session.update` to configure your session. Configurable parameters include:

- Model selection (`provider/model` format or router)
- Instructions for agent behavior
- Output modalities (`audio`, `text`, or both)
- Audio input/output settings (voice, TTS model, PCM format, speed)
- Maximum output tokens
- Tools and tool choice settings

The system supports **partial updates** during active sessions — changes take effect on the next response.

## Model Selection

Default model: `google-ai-studio/gemini-2.5-flash` (used if omitted).

Format: `provider/modelName` or `inworld/routerId`

Examples:
- `openai/gpt-4o-mini`
- `openai/gpt-4.1-nano`
- `google-ai-studio/gemini-2.5-flash`
- `inworld/<your-router-id>`

```json
{
  "type": "session.update",
  "session": {
    "model": "openai/gpt-4o-mini"
  }
}
```

## Voice Configuration

Default voice: `Dennis`

Available voices include: `Dennis`, `Olivia`, `Clive` (and others available via the TTS Playground or List Voices API).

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

## TTS Models

| Model ID | Parameters | Description |
|----------|-----------|-------------|
| `inworld-tts-1.5-mini` | 1B | Default. Faster, lower latency (~120ms) |
| `inworld-tts-1.5-max` | 8B | Higher quality, richer speech (<200ms latency) |

```json
{
  "type": "session.update",
  "session": {
    "audio": {
      "output": {
        "tts_model": "inworld-tts-1.5-max"
      }
    }
  }
}
```

## Audio Input

### Method 1: Streaming (Real-time Microphone)

Stream real-time audio using `input_audio_buffer.append` events. Audio must be **PCM16, 24 kHz, mono** format.

```javascript
ws.send(JSON.stringify({
  type: 'input_audio_buffer.append',
  audio: base64PcmChunk
}));
```

### Method 2: Pre-recorded Audio

Send complete audio via `conversation.item.create` with base64-encoded audio.

```javascript
ws.send(JSON.stringify({
  type: 'conversation.item.create',
  item: {
    type: 'message',
    role: 'user',
    content: [{
      type: 'input_audio',
      audio: base64AudioData
    }]
  }
}));
```

## Text Input

Send explicit text input via `conversation.item.create` with `input_text` content type.

```javascript
ws.send(JSON.stringify({
  type: 'conversation.item.create',
  item: {
    type: 'message',
    role: 'user',
    content: [{
      type: 'input_text',
      text: 'Hello, how are you?'
    }]
  }
}));
```

## Function Calling

### 1. Register Tools

```json
{
  "type": "session.update",
  "session": {
    "tools": [{
      "type": "function",
      "name": "get_weather",
      "description": "Get weather for a location",
      "parameters": {
        "type": "object",
        "properties": {
          "location": {
            "type": "string",
            "description": "City and state, e.g. San Francisco, CA"
          }
        },
        "required": ["location"]
      }
    }],
    "tool_choice": "auto"
  }
}
```

### 2. Handle Function Calls

Listen for `response.function_call_arguments.done` events:

```javascript
ws.on('message', (data) => {
  const event = JSON.parse(data);

  if (event.type === 'response.function_call_arguments.done') {
    const args = JSON.parse(event.arguments);
    const result = executeFunction(event.name, args);

    // Return function result
    ws.send(JSON.stringify({
      type: 'conversation.item.create',
      item: {
        type: 'function_call_output',
        call_id: event.call_id,
        output: JSON.stringify(result)
      }
    }));

    // Continue conversation
    ws.send(JSON.stringify({
      type: 'response.create'
    }));
  }
});
```

## Conversation Management

- **Retrieve items:** `conversation.item.retrieve` with `item_id`
- **Delete items:** `conversation.item.delete` with `item_id`
- Use these to manage context length and control costs

## Error Handling

Monitor `error` events containing `type`, `code`, and `param` fields. Implement reconnection/backoff strategies for transient failures.

```javascript
ws.on('message', (data) => {
  const event = JSON.parse(data);
  if (event.type === 'error') {
    console.error(`Error [${event.error.type}]: ${event.error.message}`);
  }
});
```
