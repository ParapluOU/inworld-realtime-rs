use thiserror::Error;

#[derive(Debug, Error)]
pub enum InworldError {
    #[error("not connected")]
    NotConnected,

    #[error("already connected")]
    AlreadyConnected,

    #[error("signaling error: {0}")]
    Signaling(String),

    #[error("WebRTC error: {0}")]
    WebRTC(String),

    #[error("data channel not open")]
    DataChannelNotOpen,

    #[error("session not created")]
    SessionNotCreated,

    #[error("tool not found: {0}")]
    ToolNotFound(String),

    #[error("tool already registered: {0}")]
    ToolAlreadyRegistered(String),

    #[error("deserialization error: {0}")]
    Deserialization(#[from] serde_json::Error),

    #[error("timeout: {0}")]
    Timeout(String),

    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, InworldError>;
