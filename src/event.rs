use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;

/// Wire-format event envelope. All events sent/received use this shape.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ApiEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
    #[serde(rename = "type")]
    pub event_type: String,
    /// Remaining fields flattened from the event payload
    #[serde(flatten)]
    pub data: Value,
}

/// High-level event enum for internal dispatch.
/// Uses the same event types as the OpenAI Realtime protocol,
/// which Inworld is compatible with.
#[derive(Debug, Clone)]
pub enum Event {
    // ── Session lifecycle ──────────────────────────────────────
    SessionCreated(ApiEvent),
    SessionUpdated(ApiEvent),

    // ── Conversation items ─────────────────────────────────────
    ConversationItemCreated(ApiEvent),
    ConversationItemDeleted(ApiEvent),

    // ── Input audio ────────────────────────────────────────────
    InputAudioBufferSpeechStarted(ApiEvent),
    InputAudioBufferSpeechStopped(ApiEvent),
    InputAudioBufferCommitted(ApiEvent),

    // ── Response lifecycle ─────────────────────────────────────
    ResponseCreated(ApiEvent),
    ResponseDone(ApiEvent),
    ResponseOutputItemAdded(ApiEvent),
    ResponseOutputItemDone(ApiEvent),

    // ── Content streaming ──────────────────────────────────────
    ResponseContentPartAdded(ApiEvent),
    ResponseContentPartDone(ApiEvent),
    ResponseAudioDelta(ApiEvent),
    ResponseAudioDone(ApiEvent),
    ResponseAudioTranscriptDelta(ApiEvent),
    ResponseAudioTranscriptDone(ApiEvent),
    ResponseTextDelta(ApiEvent),
    ResponseTextDone(ApiEvent),

    // ── Function calling ───────────────────────────────────────
    ResponseFunctionCallArgumentsDelta(ApiEvent),
    ResponseFunctionCallArgumentsDone(ApiEvent),

    // ── Errors ─────────────────────────────────────────────────
    Error(ApiEvent),

    // ── Transport-level ────────────────────────────────────────
    Connected,
    Disconnected { error: bool },

    // ── Catch-all for unrecognized events ──────────────────────
    Unknown(ApiEvent),
}

impl Event {
    /// Parse a raw JSON message from the data channel into a typed Event.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let api_event: ApiEvent = serde_json::from_str(json)?;
        Ok(Self::from_api_event(api_event))
    }

    pub fn from_api_event(event: ApiEvent) -> Self {
        match event.event_type.as_str() {
            "session.created" => Event::SessionCreated(event),
            "session.updated" => Event::SessionUpdated(event),
            "conversation.item.created" => Event::ConversationItemCreated(event),
            "conversation.item.deleted" => Event::ConversationItemDeleted(event),
            "input_audio_buffer.speech_started" => Event::InputAudioBufferSpeechStarted(event),
            "input_audio_buffer.speech_stopped" => Event::InputAudioBufferSpeechStopped(event),
            "input_audio_buffer.committed" => Event::InputAudioBufferCommitted(event),
            "response.created" => Event::ResponseCreated(event),
            "response.done" => Event::ResponseDone(event),
            "response.output_item.added" => Event::ResponseOutputItemAdded(event),
            "response.output_item.done" => Event::ResponseOutputItemDone(event),
            "response.content_part.added" => Event::ResponseContentPartAdded(event),
            "response.content_part.done" => Event::ResponseContentPartDone(event),
            "response.audio.delta" => Event::ResponseAudioDelta(event),
            "response.audio.done" => Event::ResponseAudioDone(event),
            "response.audio_transcript.delta" => Event::ResponseAudioTranscriptDelta(event),
            "response.audio_transcript.done" => Event::ResponseAudioTranscriptDone(event),
            "response.text.delta" => Event::ResponseTextDelta(event),
            "response.text.done" => Event::ResponseTextDone(event),
            "response.function_call_arguments.delta" => {
                Event::ResponseFunctionCallArgumentsDelta(event)
            }
            "response.function_call_arguments.done" => {
                Event::ResponseFunctionCallArgumentsDone(event)
            }
            "error" => Event::Error(event),
            _ => Event::Unknown(event),
        }
    }

    /// Get the event type string
    pub fn event_type(&self) -> &str {
        match self {
            Event::SessionCreated(_) => "session.created",
            Event::SessionUpdated(_) => "session.updated",
            Event::ConversationItemCreated(_) => "conversation.item.created",
            Event::ConversationItemDeleted(_) => "conversation.item.deleted",
            Event::InputAudioBufferSpeechStarted(_) => "input_audio_buffer.speech_started",
            Event::InputAudioBufferSpeechStopped(_) => "input_audio_buffer.speech_stopped",
            Event::InputAudioBufferCommitted(_) => "input_audio_buffer.committed",
            Event::ResponseCreated(_) => "response.created",
            Event::ResponseDone(_) => "response.done",
            Event::ResponseOutputItemAdded(_) => "response.output_item.added",
            Event::ResponseOutputItemDone(_) => "response.output_item.done",
            Event::ResponseContentPartAdded(_) => "response.content_part.added",
            Event::ResponseContentPartDone(_) => "response.content_part.done",
            Event::ResponseAudioDelta(_) => "response.audio.delta",
            Event::ResponseAudioDone(_) => "response.audio.done",
            Event::ResponseAudioTranscriptDelta(_) => "response.audio_transcript.delta",
            Event::ResponseAudioTranscriptDone(_) => "response.audio_transcript.done",
            Event::ResponseTextDelta(_) => "response.text.delta",
            Event::ResponseTextDone(_) => "response.text.done",
            Event::ResponseFunctionCallArgumentsDelta(_) => {
                "response.function_call_arguments.delta"
            }
            Event::ResponseFunctionCallArgumentsDone(_) => {
                "response.function_call_arguments.done"
            }
            Event::Error(_) => "error",
            Event::Connected => "connected",
            Event::Disconnected { .. } => "disconnected",
            Event::Unknown(e) => &e.event_type,
        }
    }

    /// Extract the inner ApiEvent, if any
    pub fn api_event(&self) -> Option<&ApiEvent> {
        match self {
            Event::SessionCreated(e)
            | Event::SessionUpdated(e)
            | Event::ConversationItemCreated(e)
            | Event::ConversationItemDeleted(e)
            | Event::InputAudioBufferSpeechStarted(e)
            | Event::InputAudioBufferSpeechStopped(e)
            | Event::InputAudioBufferCommitted(e)
            | Event::ResponseCreated(e)
            | Event::ResponseDone(e)
            | Event::ResponseOutputItemAdded(e)
            | Event::ResponseOutputItemDone(e)
            | Event::ResponseContentPartAdded(e)
            | Event::ResponseContentPartDone(e)
            | Event::ResponseAudioDelta(e)
            | Event::ResponseAudioDone(e)
            | Event::ResponseAudioTranscriptDelta(e)
            | Event::ResponseAudioTranscriptDone(e)
            | Event::ResponseTextDelta(e)
            | Event::ResponseTextDone(e)
            | Event::ResponseFunctionCallArgumentsDelta(e)
            | Event::ResponseFunctionCallArgumentsDone(e)
            | Event::Error(e)
            | Event::Unknown(e) => Some(e),
            Event::Connected | Event::Disconnected { .. } => None,
        }
    }
}

pub type EventSender = broadcast::Sender<Event>;
pub type EventReceiver = broadcast::Receiver<Event>;
