use crate::error::{InworldError, Result};
use crate::event::{Event, EventSender};
use crate::signaling::{IceServer, SignalingClient};
use log::{debug, error, info, warn};
use std::sync::Arc;
use tokio::sync::Mutex;
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::{MediaEngine, MIME_TYPE_OPUS};
use webrtc::api::APIBuilder;
use webrtc::data_channel::data_channel_message::DataChannelMessage;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_credential_type::RTCIceCredentialType;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::rtp_transceiver::rtp_codec::RTCRtpCodecCapability;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;
use webrtc::track::track_remote::TrackRemote;

/// WebRTC transport for the Inworld Realtime API.
///
/// Handles:
/// - ICE server discovery and PeerConnection setup
/// - SDP offer/answer exchange via HTTP signaling
/// - Data channel (`oai-events`) for JSON event messaging
/// - Audio tracks for sending/receiving voice data
pub struct WebRtcTransport {
    signaling: SignalingClient,
    peer_connection: Arc<Mutex<Option<Arc<RTCPeerConnection>>>>,
    data_channel: Arc<Mutex<Option<Arc<RTCDataChannel>>>>,
    event_sender: EventSender,
    audio_track: Arc<Mutex<Option<Arc<TrackLocalStaticSample>>>>,
    model: Option<String>,
}

impl WebRtcTransport {
    pub fn new(api_key: &str, event_sender: EventSender, model: Option<String>) -> Self {
        Self {
            signaling: SignalingClient::new(api_key),
            peer_connection: Arc::new(Mutex::new(None)),
            data_channel: Arc::new(Mutex::new(None)),
            event_sender,
            audio_track: Arc::new(Mutex::new(None)),
            model,
        }
    }

    /// Establish the WebRTC connection:
    /// 1. Fetch ICE servers
    /// 2. Create PeerConnection
    /// 3. Create data channel "oai-events"
    /// 4. Add audio transceiver for sending microphone audio
    /// 5. Create SDP offer
    /// 6. Exchange offer/answer via HTTP signaling
    /// 7. Set remote description
    pub async fn connect(&self) -> Result<()> {
        if self.is_connected().await {
            return Err(InworldError::AlreadyConnected);
        }

        info!("fetching ICE servers...");
        let ice_servers = self
            .signaling
            .get_ice_servers()
            .await
            .map_err(|e| InworldError::Signaling(e.to_string()))?;

        info!("creating PeerConnection with {} ICE servers", ice_servers.len());
        let pc = self
            .create_peer_connection(&ice_servers)
            .await
            .map_err(|e| InworldError::WebRTC(e.to_string()))?;

        // Create data channel for events (named "oai-events" per Inworld/OpenAI protocol)
        let dc = pc
            .create_data_channel("oai-events", None)
            .await
            .map_err(|e| InworldError::WebRTC(format!("create data channel: {}", e)))?;

        // Set up data channel event handlers
        self.setup_data_channel_handlers(Arc::clone(&dc)).await;

        // Add audio transceiver for microphone input
        let audio_track = Arc::new(TrackLocalStaticSample::new(
            RTCRtpCodecCapability {
                mime_type: MIME_TYPE_OPUS.to_string(),
                ..Default::default()
            },
            "audio-input".to_string(),
            "inworld-audio".to_string(),
        ));

        pc.add_track(Arc::clone(&audio_track) as Arc<dyn webrtc::track::track_local::TrackLocal + Send + Sync>)
            .await
            .map_err(|e| InworldError::WebRTC(format!("add audio track: {}", e)))?;

        // Set up handler for incoming audio tracks (AI voice response)
        pc.on_track(Box::new(
            move |track: Arc<TrackRemote>, _receiver, _transceiver| {
                Box::pin(async move {
                    info!(
                        "received remote audio track: codec={}",
                        track.codec().capability.mime_type
                    );
                    // Audio from the AI comes over RTP, not the data channel.
                    // The consumer can read from the track directly.
                    tokio::spawn(async move {
                        let mut buf = vec![0u8; 1500];
                        loop {
                            match track.read(&mut buf).await {
                                Ok((_rtp_packet, _)) => {
                                    // RTP audio packets are handled at the transport level.
                                    // Higher-level audio processing would happen here.
                                }
                                Err(e) => {
                                    warn!("remote audio track read error: {}", e);
                                    break;
                                }
                            }
                        }
                    });
                })
            },
        ));

        // Set up connection state handler
        let event_sender = self.event_sender.clone();
        pc.on_peer_connection_state_change(Box::new(move |state: RTCPeerConnectionState| {
            let event_sender = event_sender.clone();
            Box::pin(async move {
                info!("PeerConnection state: {}", state);
                match state {
                    RTCPeerConnectionState::Connected => {
                        let _ = event_sender.send(Event::Connected);
                    }
                    RTCPeerConnectionState::Disconnected
                    | RTCPeerConnectionState::Failed
                    | RTCPeerConnectionState::Closed => {
                        let _ = event_sender.send(Event::Disconnected {
                            error: state == RTCPeerConnectionState::Failed,
                        });
                    }
                    _ => {}
                }
            })
        }));

        // Create and set local SDP offer
        let offer = pc
            .create_offer(None)
            .await
            .map_err(|e| InworldError::WebRTC(format!("create offer: {}", e)))?;

        pc.set_local_description(offer.clone())
            .await
            .map_err(|e| InworldError::WebRTC(format!("set local description: {}", e)))?;

        // Wait for ICE gathering to complete
        let mut gathering_complete = pc.gathering_complete_promise().await;
        let _ = gathering_complete.recv().await;

        let local_desc = pc
            .local_description()
            .await
            .ok_or_else(|| InworldError::WebRTC("no local description after gathering".into()))?;

        info!("exchanging SDP offer via signaling...");
        let answer = self
            .signaling
            .create_call(&local_desc.sdp, self.model.as_deref())
            .await
            .map_err(|e| InworldError::Signaling(e.to_string()))?;

        // Set remote SDP answer
        let remote_desc = RTCSessionDescription::answer(answer.sdp)
            .map_err(|e| InworldError::WebRTC(format!("parse SDP answer: {}", e)))?;

        pc.set_remote_description(remote_desc)
            .await
            .map_err(|e| InworldError::WebRTC(format!("set remote description: {}", e)))?;

        info!("WebRTC connection established");

        // Store references
        *self.peer_connection.lock().await = Some(Arc::clone(&pc));
        *self.data_channel.lock().await = Some(dc);
        *self.audio_track.lock().await = Some(audio_track);

        Ok(())
    }

    /// Send a JSON event through the data channel.
    pub async fn send_event(&self, event_type: &str, data: serde_json::Value) -> Result<()> {
        let dc = self
            .data_channel
            .lock()
            .await
            .clone()
            .ok_or(InworldError::DataChannelNotOpen)?;

        let mut event = data;
        event["type"] = serde_json::Value::String(event_type.to_string());

        if event.get("event_id").is_none() {
            event["event_id"] =
                serde_json::Value::String(format!("evt_{}", uuid::Uuid::new_v4()));
        }

        let json = serde_json::to_string(&event)?;
        debug!("sending event: {}", event_type);

        dc.send_text(json)
            .await
            .map_err(|e| InworldError::WebRTC(format!("send on data channel: {}", e)))?;

        Ok(())
    }

    /// Close the WebRTC connection.
    pub async fn disconnect(&self) -> Result<()> {
        if let Some(pc) = self.peer_connection.lock().await.take() {
            pc.close()
                .await
                .map_err(|e| InworldError::WebRTC(format!("close: {}", e)))?;
        }
        *self.data_channel.lock().await = None;
        *self.audio_track.lock().await = None;
        info!("WebRTC disconnected");
        Ok(())
    }

    pub async fn is_connected(&self) -> bool {
        if let Some(pc) = self.peer_connection.lock().await.as_ref() {
            matches!(
                pc.connection_state(),
                RTCPeerConnectionState::Connected | RTCPeerConnectionState::Connecting
            )
        } else {
            false
        }
    }

    /// Get a reference to the local audio track for writing samples.
    pub async fn audio_track(&self) -> Option<Arc<TrackLocalStaticSample>> {
        self.audio_track.lock().await.clone()
    }

    // ── Private helpers ────────────────────────────────────────

    async fn create_peer_connection(
        &self,
        ice_servers: &[IceServer],
    ) -> anyhow::Result<Arc<RTCPeerConnection>> {
        let mut media_engine = MediaEngine::default();
        media_engine.register_default_codecs()?;

        let mut registry = Registry::new();
        registry = register_default_interceptors(registry, &mut media_engine)?;

        let api = APIBuilder::new()
            .with_media_engine(media_engine)
            .with_interceptor_registry(registry)
            .build();

        let rtc_ice_servers: Vec<RTCIceServer> = ice_servers
            .iter()
            .map(|s| RTCIceServer {
                urls: s.urls.clone(),
                username: s.username.clone().unwrap_or_default(),
                credential: s.credential.clone().unwrap_or_default(),
                credential_type: if s.credential.is_some() {
                    RTCIceCredentialType::Password
                } else {
                    RTCIceCredentialType::Unspecified
                },
                ..Default::default()
            })
            .collect();

        let config = RTCConfiguration {
            ice_servers: rtc_ice_servers,
            ..Default::default()
        };

        let pc = api.new_peer_connection(config).await?;
        Ok(Arc::new(pc))
    }

    async fn setup_data_channel_handlers(&self, dc: Arc<RTCDataChannel>) {
        dc.on_open(Box::new(move || {
            info!("data channel 'oai-events' opened");
            Box::pin(async {})
        }));

        let event_sender_msg = self.event_sender.clone();
        dc.on_message(Box::new(move |msg: DataChannelMessage| {
            let event_sender = event_sender_msg.clone();
            Box::pin(async move {
                let text = match String::from_utf8(msg.data.to_vec()) {
                    Ok(t) => t,
                    Err(e) => {
                        error!("non-UTF8 data channel message: {}", e);
                        return;
                    }
                };

                match Event::from_json(&text) {
                    Ok(event) => {
                        debug!("received event: {}", event.event_type());
                        let _ = event_sender.send(event);
                    }
                    Err(e) => {
                        error!("failed to parse data channel event: {} — raw: {}", e, text);
                    }
                }
            })
        }));

        let event_sender_close = self.event_sender.clone();
        dc.on_close(Box::new(move || {
            warn!("data channel closed");
            let event_sender = event_sender_close.clone();
            Box::pin(async move {
                let _ = event_sender.send(Event::Disconnected { error: false });
            })
        }));

        dc.on_error(Box::new(move |e| {
            error!("data channel error: {}", e);
            Box::pin(async {})
        }));
    }
}
