use serde::{Deserialize, Serialize};

/// Session configuration for the Inworld Realtime API.
/// Compatible with the OpenAI Realtime protocol, with Inworld-specific extensions.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionConfig {
    /// LLM model in "provider/model" format, e.g. "google-ai-studio/gemini-2.5-flash"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,

    /// System instructions / prompt
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    /// Output modalities: ["audio", "text"], ["audio"], or ["text"]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modalities: Option<Vec<Modality>>,

    /// Audio configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioConfig>,

    /// Tool definitions for function calling
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolDefinition>>,

    /// Tool selection strategy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,

    /// Response temperature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,

    /// Max output tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<MaxOutputTokens>,

    /// Turn detection configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_detection: Option<TurnDetection>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            model: Some("google-ai-studio/gemini-2.5-flash".to_string()),
            instructions: None,
            modalities: Some(vec![Modality::Audio, Modality::Text]),
            audio: Some(AudioConfig::default()),
            tools: None,
            tool_choice: Some(ToolChoice::Auto),
            temperature: Some(0.8),
            max_output_tokens: None,
            turn_detection: Some(TurnDetection::default()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AudioConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<AudioInputConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<AudioOutputConfig>,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            input: Some(AudioInputConfig::default()),
            output: Some(AudioOutputConfig::default()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AudioInputConfig {
    /// Audio format: "pcm16" (WebSocket) or handled natively (WebRTC)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AudioFormat>,
    /// Sample rate in Hz
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
}

impl Default for AudioInputConfig {
    fn default() -> Self {
        Self {
            format: Some(AudioFormat::Pcm16),
            sample_rate: Some(24000),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AudioOutputConfig {
    /// Voice name (e.g. "Dennis")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// TTS model: "inworld-tts-1.5-mini" or "inworld-tts-1.5-max"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tts_model: Option<String>,
    /// Audio format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AudioFormat>,
    /// Sample rate in Hz
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
}

impl Default for AudioOutputConfig {
    fn default() -> Self {
        Self {
            voice: Some("Dennis".to_string()),
            tts_model: Some("inworld-tts-1.5-mini".to_string()),
            format: Some(AudioFormat::Pcm16),
            sample_rate: Some(24000),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AudioFormat {
    Pcm16,
    G711Ulaw,
    G711Alaw,
    Opus,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Modality {
    Audio,
    Text,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ToolChoice {
    Auto,
    None,
    Required,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub tool_type: ToolType,
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "snake_case")]
pub enum ToolType {
    #[default]
    Function,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum MaxOutputTokens {
    Inf,
    Number(u32),
}

/// Turn detection using Inworld's semantic VAD
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TurnDetection {
    #[serde(rename = "type")]
    pub detection_type: TurnDetectionType,
    /// VAD eagerness: "low", "medium", "high"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eagerness: Option<VadEagerness>,
    /// Automatically create a response when speech stops
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_response: Option<bool>,
    /// Automatically interrupt when user speaks
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interrupt_response: Option<bool>,
}

impl Default for TurnDetection {
    fn default() -> Self {
        Self {
            detection_type: TurnDetectionType::SemanticVad,
            eagerness: Some(VadEagerness::Medium),
            create_response: Some(true),
            interrupt_response: Some(true),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "snake_case")]
pub enum TurnDetectionType {
    #[default]
    SemanticVad,
    ServerVad,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "snake_case")]
pub enum VadEagerness {
    Low,
    #[default]
    Medium,
    High,
}
