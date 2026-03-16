# WebRTC Connection

Connect to the Inworld Realtime API using WebRTC for low-latency audio, with JSON events over a data channel. The service bridges your peer connection to the same realtime service used by the WebSocket transport, transcoding OPUS <-> PCM16 and forwarding events transparently.

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/v1/realtime/calls` | SDP offer/answer exchange |
| `GET` | `/v1/realtime/ice-servers` | Returns STUN/TURN configuration |

## Authentication

Pass your Inworld API key as a Bearer token in the Authorization header. The proxy forwards it to the realtime service.

> **Important:** Keep API keys server-side. Serve them to browsers via backend endpoints.

```
Authorization: Bearer <api-key>
```

## Connection Flow

1. Fetch ICE server configuration from `/v1/realtime/ice-servers`
2. Create an `RTCPeerConnection` with the ICE servers
3. Establish a data channel named `oai-events`
4. Exchange SDP offers/answers via `POST /v1/realtime/calls`
5. Send session configuration through the data channel once connected

## Audio Handling

Unlike WebSocket's manual base64 encoding, WebRTC handles audio natively:

- **Input:** Browsers capture microphone input as OPUS and send it over RTP automatically
- **Output:** AI audio returns as an RTP track for direct playback — no manual decoding required

## Implementation Options

### Option 1: Direct WebRTC

Manual peer connection setup with data channel creation and SDP exchange in client code. Gives full control over the connection lifecycle.

### Option 2: OpenAI Agents SDK

Automates the entire WebRTC lifecycle, handling connection management and audio playback automatically. Simplifies integration.

## Comparison to WebSocket

| Feature | WebRTC | WebSocket |
|---------|--------|-----------|
| Latency | Lower (UDP) | Higher (TCP) |
| Audio handling | Native (automatic) | Manual (base64 PCM16) |
| Best for | Browser-native voice | Server-side applications |
