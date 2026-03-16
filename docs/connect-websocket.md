# WebSocket Connection

Connect to the Inworld Realtime API via WebSocket for speech-to-speech interactions. For browser-native, low-latency voice, see the WebRTC documentation instead.

## Endpoint

```
wss://api.inworld.ai/api/v1/realtime/session?key=<session-id>&protocol=realtime
```

### Parameters

| Parameter | Value | Description |
|-----------|-------|-------------|
| `key` | Session ID | Session ID from your Inworld application |
| `protocol` | `realtime` | Must be set to "realtime" |

## Authentication

### Server-side (Node.js)

```
Authorization: Basic <base64-api-key>
```

API keys from the Inworld Portal are already Base64-encoded.

### Client-side (Browser)

```
Authorization: Bearer <jwt-token>
```

Requires JWT minting on the backend. See the sample application for implementation details.

## Communication Flow

1. Establish connection and receive `session.created` confirmation
2. Send `session.update` with instructions and audio settings
3. Stream audio or text content
4. Handle `response.create` with output processing until completion

## Session Configuration

The `session.update` message supports partial updates, allowing dynamic modifications to prompts, voice settings, model selection, and tools during active conversations.

```json
{
  "type": "session.update",
  "session": {
    "model": "openai/gpt-4o-mini",
    "instructions": "You are a helpful assistant.",
    "output_modalities": ["audio", "text"],
    "audio": {
      "input": {
        "format": "pcm16",
        "sample_rate": 24000,
        "channels": 1,
        "turn_detection": {
          "type": "semantic_vad",
          "eagerness": "medium",
          "create_response": true,
          "interrupt_response": true
        }
      },
      "output": {
        "voice": "Dennis",
        "speed": 1.0
      }
    },
    "tools": [
      {
        "type": "function",
        "name": "get_weather",
        "description": "Get the weather for a location",
        "parameters": {
          "type": "object",
          "properties": {
            "location": {
              "type": "string",
              "description": "City and state"
            }
          },
          "required": ["location"]
        }
      }
    ]
  }
}
```

## Audio Specifications

Audio must be **PCM16, 24 kHz mono, base64 encoded** with recommended chunk sizes of **100-200 milliseconds**.

### Sending Audio

```javascript
ws.send(JSON.stringify({
  type: 'input_audio_buffer.append',
  audio: base64PcmChunk
}));
```

### Clearing Audio Buffer

```javascript
ws.send(JSON.stringify({
  type: 'input_audio_buffer.clear'
}));
```

## Text Input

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

## Event Categories

| Category | Events |
|----------|--------|
| **Session** | `session.created`, `session.updated` |
| **Conversation** | `conversation.item.created`, `conversation.item.added`, `conversation.item.done`, `conversation.item.deleted`, `conversation.item.retrieved` |
| **Response** | `response.create`, `response.created`, `response.output_item.added`, `response.text.delta`, `response.output_audio.delta`, `response.done`, `response.cancel` |
| **Audio/VAD** | `input_audio_buffer.append`, `input_audio_buffer.clear`, `input_audio_buffer.speech_started`, `input_audio_buffer.speech_stopped` |
| **Transcription** | `transcription.delta`, `transcription.done` |
| **Error** | `error` |

## Complete Node.js Example

```javascript
import WebSocket from 'ws';

const ws = new WebSocket(
  'wss://api.inworld.ai/api/v1/realtime/session?key=voice-session&protocol=realtime',
  { headers: { Authorization: `Basic ${process.env.INWORLD_API_KEY}` } }
);

ws.on('open', () => {
  console.log('Connected');
});

ws.on('message', (raw) => {
  const event = JSON.parse(raw.toString());

  switch (event.type) {
    case 'session.created':
      console.log('Session created');
      sendSessionUpdate();
      break;

    case 'session.updated':
      console.log('Session configured');
      break;

    case 'input_audio_buffer.speech_started':
      console.log('Speech detected');
      break;

    case 'input_audio_buffer.speech_stopped':
      console.log('Speech ended');
      break;

    case 'transcription.delta':
      process.stdout.write(event.delta);
      break;

    case 'transcription.done':
      console.log('\nTranscription complete:', event.transcript);
      break;

    case 'response.output_audio.delta':
      // Handle audio output chunk (base64 PCM16)
      const audioBuffer = Buffer.from(event.delta, 'base64');
      // Play or process audio...
      break;

    case 'response.done':
      console.log('Response complete');
      break;

    case 'error':
      console.error('Error:', event.error);
      break;
  }
});

function sendSessionUpdate() {
  ws.send(JSON.stringify({
    type: 'session.update',
    session: {
      instructions: 'You are a friendly voice assistant.',
      output_modalities: ['audio', 'text'],
      audio: {
        input: {
          format: 'pcm16',
          sample_rate: 24000,
          channels: 1
        },
        output: {
          voice: 'Dennis'
        }
      }
    }
  }));
}

function sendTextMessage(text) {
  ws.send(JSON.stringify({
    type: 'conversation.item.create',
    item: {
      type: 'message',
      role: 'user',
      content: [{ type: 'input_text', text }]
    }
  }));
}

function createResponse() {
  ws.send(JSON.stringify({ type: 'response.create' }));
}

function cancelResponse() {
  ws.send(JSON.stringify({ type: 'response.cancel' }));
}

function sendAudioChunk(base64Audio) {
  ws.send(JSON.stringify({
    type: 'input_audio_buffer.append',
    audio: base64Audio
  }));
}

function clearAudioBuffer() {
  ws.send(JSON.stringify({
    type: 'input_audio_buffer.clear'
  }));
}

ws.on('close', () => console.log('Disconnected'));
ws.on('error', (e) => console.error('WebSocket error:', e.message));
```

## Additional Resources

See the full API reference for complete event schemas and specifications.
