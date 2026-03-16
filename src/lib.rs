//! # Inworld Realtime Client
//!
//! Rust client for the [Inworld Realtime API](https://docs.inworld.ai/docs/realtime/overview.md),
//! using WebRTC transport for low-latency speech-to-speech conversations with tool calling support.
//!
//! The Inworld Realtime API follows the OpenAI Realtime protocol with extensions for
//! Inworld's TTS voices, semantic VAD, and router-based model selection.
//!
//! ## Transport
//!
//! This client uses **WebRTC** as the primary transport:
//! - JSON events flow over a data channel named `oai-events`
//! - Audio flows over RTP tracks (OPUS encoded), avoiding manual base64 PCM encoding
//! - SDP offer/answer exchange happens via HTTP signaling endpoints
//!
//! ## Tool Calling
//!
//! Tools are defined in the session config and handlers are registered on the client.
//! When the model invokes a tool, the event loop automatically calls the handler
//! and sends the result back, then triggers a continuation response.

mod client;
mod error;
mod event;
mod session;
mod signaling;
mod tool;
pub mod transport;

pub use client::{ClientConfig, InworldClient};
pub use error::{InworldError, Result};
pub use event::{ApiEvent, Event, EventReceiver, EventSender};
pub use session::*;
pub use tool::{AsyncToolCallback, SyncToolCallback, ToolCallback, ToolHandler};
