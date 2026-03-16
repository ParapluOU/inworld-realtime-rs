use anyhow::Context;
use serde::{Deserialize, Serialize};

const BASE_URL: &str = "https://api.inworld.ai/api";

/// HTTP signaling client for establishing WebRTC connections with Inworld.
pub struct SignalingClient {
    http: reqwest::Client,
    api_key: String,
}

/// Response from POST /v1/realtime/calls (SDP answer + session info)
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CallResponse {
    /// SDP answer from the server
    pub sdp: String,
    /// Session ID for this call
    #[serde(default)]
    pub session_id: Option<String>,
}

/// ICE server configuration returned by GET /v1/realtime/ice-servers
#[derive(Debug, Deserialize, Clone)]
pub struct IceServer {
    pub urls: Vec<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub credential: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct IceServersResponse {
    pub ice_servers: Vec<IceServer>,
}

/// SDP offer payload
#[derive(Debug, Serialize)]
struct CreateCallRequest {
    sdp: String,
    /// Model to use, e.g. "google-ai-studio/gemini-2.5-flash"
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
}

impl SignalingClient {
    pub fn new(api_key: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_key: api_key.to_string(),
        }
    }

    /// Fetch STUN/TURN server configuration.
    pub async fn get_ice_servers(&self) -> anyhow::Result<Vec<IceServer>> {
        let resp = self
            .http
            .get(format!("{}/v1/realtime/ice-servers", BASE_URL))
            .header("Authorization", format!("Basic {}", self.encoded_key()))
            .send()
            .await
            .context("fetching ICE servers")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("ICE servers request failed ({}): {}", status, body);
        }

        let ice: IceServersResponse = resp.json().await.context("parsing ICE servers")?;
        Ok(ice.ice_servers)
    }

    /// Exchange SDP offer for SDP answer, establishing the WebRTC call.
    pub async fn create_call(
        &self,
        sdp_offer: &str,
        model: Option<&str>,
    ) -> anyhow::Result<CallResponse> {
        let body = CreateCallRequest {
            sdp: sdp_offer.to_string(),
            model: model.map(String::from),
        };

        let resp = self
            .http
            .post(format!("{}/v1/realtime/calls", BASE_URL))
            .header("Authorization", format!("Basic {}", self.encoded_key()))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .context("creating call")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("create call failed ({}): {}", status, body);
        }

        resp.json().await.context("parsing call response")
    }

    fn encoded_key(&self) -> String {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.encode(&self.api_key)
    }
}
