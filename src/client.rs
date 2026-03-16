use crate::error::{InworldError, Result};
use crate::event::{ApiEvent, Event, EventReceiver, EventSender};
use crate::session::{SessionConfig, ToolDefinition};
use crate::tool::{ToolCallback, ToolHandler};
use crate::transport::WebRtcTransport;
use log::{debug, error, info, warn};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use tokio::task::JoinHandle;
use tokio::time::Duration;

/// Configuration for creating an InworldClient.
pub struct ClientConfig {
    /// Inworld API key
    pub api_key: String,
    /// Session configuration
    pub session: SessionConfig,
    /// Enable debug logging
    pub debug: bool,
}

/// High-level client for the Inworld Realtime API over WebRTC.
///
/// # Example
/// ```no_run
/// use inworld_realtime_client::{InworldClient, ClientConfig, SessionConfig, ToolDefinition, ToolType};
/// use serde_json::json;
///
/// # async fn example() -> anyhow::Result<()> {
/// let config = ClientConfig {
///     api_key: std::env::var("INWORLD_API_KEY")?,
///     session: SessionConfig {
///         instructions: Some("You are a helpful music transcription assistant.".into()),
///         tools: Some(vec![ToolDefinition {
///             tool_type: ToolType::Function,
///             name: "set_note".into(),
///             description: "Set a note at the current cursor position".into(),
///             parameters: json!({
///                 "type": "object",
///                 "properties": {
///                     "note": { "type": "string" },
///                     "octave": { "type": "integer" }
///                 },
///                 "required": ["note"]
///             }),
///         }]),
///         ..Default::default()
///     },
///     debug: false,
/// };
///
/// let (client, event_loop) = InworldClient::start(config).await?;
///
/// // Register tool handler
/// client.add_tool_handler("set_note", Arc::new(
///     inworld_realtime_client::SyncToolCallback(|args| {
///         println!("Setting note: {}", args);
///         Ok(json!({"success": true}))
///     })
/// )).await?;
///
/// // Send a text message
/// client.send_text("Please set a C note in the 4th octave").await?;
///
/// // The event loop handles tool calls automatically
/// event_loop.await??;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct InworldClient {
    transport: Arc<WebRtcTransport>,
    session_config: Arc<Mutex<SessionConfig>>,
    tools: Arc<Mutex<HashMap<String, ToolHandler>>>,
    event_sender: EventSender,
    session_created: Arc<Mutex<bool>>,
}

impl InworldClient {
    /// Create, connect, and initialize the client. Returns the client and an event loop handle.
    pub async fn start(config: ClientConfig) -> Result<(Self, JoinHandle<Result<()>>)> {
        let (event_sender, _) = broadcast::channel(256);

        let transport = Arc::new(WebRtcTransport::new(
            &config.api_key,
            event_sender.clone(),
            config.session.model.clone(),
        ));

        let client = Self {
            transport,
            session_config: Arc::new(Mutex::new(config.session)),
            tools: Arc::new(Mutex::new(HashMap::new())),
            event_sender,
            session_created: Arc::new(Mutex::new(false)),
        };

        // Connect WebRTC
        client.transport.connect().await?;

        // Start event loop
        let event_loop_handle = client.spawn_event_loop().await;

        // Wait for data channel to open, then send session.update
        client.wait_for_data_channel().await?;
        client.send_session_update().await?;

        // Wait for session.created confirmation
        client.wait_for_session_created().await?;

        Ok((client, event_loop_handle))
    }

    /// Subscribe to events from this client.
    pub fn on_event(&self) -> EventReceiver {
        self.event_sender.subscribe()
    }

    /// Send a text message to the conversation.
    pub async fn send_text(&self, text: &str) -> Result<()> {
        self.transport
            .send_event(
                "conversation.item.create",
                json!({
                    "item": {
                        "type": "message",
                        "role": "user",
                        "content": [{
                            "type": "input_text",
                            "text": text
                        }]
                    }
                }),
            )
            .await?;

        // Trigger response generation
        self.create_response().await
    }

    /// Send audio data as a pre-recorded conversation item.
    /// Audio should be base64-encoded PCM16 24kHz mono, or OPUS.
    pub async fn send_audio(&self, audio_base64: &str) -> Result<()> {
        self.transport
            .send_event(
                "conversation.item.create",
                json!({
                    "item": {
                        "type": "message",
                        "role": "user",
                        "content": [{
                            "type": "input_audio",
                            "audio": audio_base64
                        }]
                    }
                }),
            )
            .await?;

        self.create_response().await
    }

    /// Append streaming audio to the input buffer.
    /// Audio should be base64-encoded PCM16 24kHz mono.
    pub async fn append_input_audio(&self, audio_base64: &str) -> Result<()> {
        self.transport
            .send_event(
                "input_audio_buffer.append",
                json!({ "audio": audio_base64 }),
            )
            .await
    }

    /// Commit the input audio buffer (triggers VAD processing).
    pub async fn commit_input_audio(&self) -> Result<()> {
        self.transport
            .send_event("input_audio_buffer.commit", json!({}))
            .await
    }

    /// Clear the input audio buffer.
    pub async fn clear_input_audio(&self) -> Result<()> {
        self.transport
            .send_event("input_audio_buffer.clear", json!({}))
            .await
    }

    /// Request a response from the model.
    pub async fn create_response(&self) -> Result<()> {
        self.transport
            .send_event("response.create", json!({}))
            .await
    }

    /// Cancel an in-progress response.
    pub async fn cancel_response(&self) -> Result<()> {
        self.transport
            .send_event("response.cancel", json!({}))
            .await
    }

    /// Delete a conversation item by ID.
    pub async fn delete_item(&self, item_id: &str) -> Result<()> {
        self.transport
            .send_event(
                "conversation.item.delete",
                json!({ "item_id": item_id }),
            )
            .await
    }

    /// Retrieve a conversation item by ID.
    pub async fn retrieve_item(&self, item_id: &str) -> Result<()> {
        self.transport
            .send_event(
                "conversation.item.retrieve",
                json!({ "item_id": item_id }),
            )
            .await
    }

    /// Update the session configuration mid-conversation.
    pub async fn update_session(&self, config: SessionConfig) -> Result<()> {
        *self.session_config.lock().await = config;
        self.send_session_update().await
    }

    /// Register a tool handler. The tool must already be defined in the session config's tools array.
    pub async fn add_tool_handler(
        &self,
        name: &str,
        callback: Arc<dyn ToolCallback>,
    ) -> Result<()> {
        let session = self.session_config.lock().await;
        let definition = session
            .tools
            .as_ref()
            .and_then(|tools| tools.iter().find(|t| t.name == name))
            .ok_or_else(|| InworldError::ToolNotFound(name.to_string()))?
            .clone();

        self.tools.lock().await.insert(
            name.to_string(),
            ToolHandler {
                definition,
                handler: callback,
            },
        );

        Ok(())
    }

    /// Register a tool with both definition and handler at once.
    /// This also adds the tool to the session config and sends an update.
    pub async fn add_tool(
        &self,
        definition: ToolDefinition,
        callback: Arc<dyn ToolCallback>,
    ) -> Result<()> {
        let name = definition.name.clone();

        // Add to session config
        {
            let mut session = self.session_config.lock().await;
            let tools = session.tools.get_or_insert_with(Vec::new);
            if tools.iter().any(|t| t.name == name) {
                return Err(InworldError::ToolAlreadyRegistered(name));
            }
            tools.push(definition.clone());
        }

        // Register handler
        self.tools.lock().await.insert(
            name,
            ToolHandler {
                definition,
                handler: callback,
            },
        );

        // Send updated session to server
        self.send_session_update().await
    }

    /// Remove a tool by name.
    pub async fn remove_tool(&self, name: &str) -> Result<()> {
        self.tools.lock().await.remove(name);
        {
            let mut session = self.session_config.lock().await;
            if let Some(tools) = &mut session.tools {
                tools.retain(|t| t.name != name);
            }
        }
        self.send_session_update().await
    }

    /// Disconnect from the Inworld Realtime API.
    pub async fn disconnect(&self) -> Result<()> {
        self.transport.disconnect().await
    }

    pub async fn is_connected(&self) -> bool {
        self.transport.is_connected().await
    }

    // ── Private ────────────────────────────────────────────────

    async fn send_session_update(&self) -> Result<()> {
        let session = self.session_config.lock().await.clone();
        self.transport
            .send_event("session.update", json!({ "session": session }))
            .await
    }

    async fn wait_for_data_channel(&self) -> Result<()> {
        // The data channel opens after ICE completes.
        // We wait for the Connected event or a short timeout.
        let mut rx = self.event_sender.subscribe();
        let timeout = tokio::time::timeout(Duration::from_secs(15), async {
            loop {
                match rx.recv().await {
                    Ok(Event::Connected) => return Ok(()),
                    Ok(_) => continue,
                    Err(e) => {
                        return Err(InworldError::Other(anyhow::anyhow!(
                            "event channel error: {}",
                            e
                        )))
                    }
                }
            }
        });

        timeout
            .await
            .map_err(|_| InworldError::Timeout("waiting for WebRTC connection".into()))?
    }

    async fn wait_for_session_created(&self) -> Result<()> {
        let mut rx = self.event_sender.subscribe();
        let timeout = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                match rx.recv().await {
                    Ok(Event::SessionCreated(_)) => {
                        *self.session_created.lock().await = true;
                        return Ok(());
                    }
                    Ok(_) => continue,
                    Err(e) => {
                        return Err(InworldError::Other(anyhow::anyhow!(
                            "event channel error: {}",
                            e
                        )))
                    }
                }
            }
        });

        timeout
            .await
            .map_err(|_| InworldError::Timeout("waiting for session.created".into()))?
    }

    async fn spawn_event_loop(&self) -> JoinHandle<Result<()>> {
        let client = self.clone();
        tokio::spawn(async move { client.run_event_loop().await })
    }

    async fn run_event_loop(&self) -> Result<()> {
        let mut rx = self.event_sender.subscribe();
        debug!("event loop started");

        loop {
            match rx.recv().await {
                Ok(event) => {
                    let should_stop = self.handle_event(event).await?;
                    if should_stop {
                        break;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    warn!("event loop lagged, skipped {} events", n);
                }
                Err(broadcast::error::RecvError::Closed) => {
                    debug!("event channel closed, stopping event loop");
                    break;
                }
            }
        }

        Ok(())
    }

    async fn handle_event(&self, event: Event) -> Result<bool> {
        match &event {
            Event::SessionCreated(_) => {
                info!("session created");
                *self.session_created.lock().await = true;
            }
            Event::SessionUpdated(_) => {
                debug!("session updated");
            }
            Event::ResponseFunctionCallArgumentsDone(api_event) => {
                self.handle_function_call(api_event).await?;
            }
            Event::Error(api_event) => {
                error!("server error: {:?}", api_event.data);
            }
            Event::Disconnected { error } => {
                warn!("disconnected (error={})", error);
                return Ok(true);
            }
            _ => {}
        }

        Ok(false)
    }

    async fn handle_function_call(&self, api_event: &ApiEvent) -> Result<()> {
        let call_id = api_event.data["call_id"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let name = api_event.data["name"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let arguments_str = api_event.data["arguments"]
            .as_str()
            .unwrap_or("{}");

        let arguments: Value = serde_json::from_str(arguments_str).unwrap_or(json!({}));

        info!("tool call: {}({:?})", name, arguments);

        let handler = {
            let tools = self.tools.lock().await;
            tools.get(&name).cloned()
        };

        let Some(handler) = handler else {
            warn!("no handler registered for tool '{}'", name);
            // Send error output back so the model knows
            self.transport
                .send_event(
                    "conversation.item.create",
                    json!({
                        "item": {
                            "type": "function_call_output",
                            "call_id": call_id,
                            "output": json!({"error": format!("tool '{}' not found", name)}).to_string()
                        }
                    }),
                )
                .await?;
            self.create_response().await?;
            return Ok(());
        };

        match handler.handler.call(arguments).await {
            Ok(result) => {
                self.transport
                    .send_event(
                        "conversation.item.create",
                        json!({
                            "item": {
                                "type": "function_call_output",
                                "call_id": call_id,
                                "output": serde_json::to_string(&result)
                                    .unwrap_or_else(|_| "{}".to_string())
                            }
                        }),
                    )
                    .await?;
            }
            Err(e) => {
                error!("tool '{}' failed: {}", name, e);
                self.transport
                    .send_event(
                        "conversation.item.create",
                        json!({
                            "item": {
                                "type": "function_call_output",
                                "call_id": call_id,
                                "output": json!({"error": e.to_string()}).to_string()
                            }
                        }),
                    )
                    .await?;
            }
        }

        // Continue the conversation after tool output
        self.create_response().await?;
        Ok(())
    }
}
