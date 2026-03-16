# Models

Inworld provides three primary model categories: Text-to-Speech (TTS), Large Language Models (LLM), and Embeddings.

## TTS (Text-to-Speech)

Text-to-Speech models can be used to generate high-quality audio for your application, such as powering a character's voice.

### Current Generation

| Model | ID | Parameters | Latency | Languages | Features |
|-------|-----|-----------|---------|-----------|----------|
| **Inworld TTS 1.5 Max** | `inworld-tts-1.5-max` | 8B | < 200ms median | 15 | Voice cloning, phonetic timestamps, visemes |
| **Inworld TTS 1.5 Mini** | `inworld-tts-1.5-mini` | 1B | ~120ms | 15 | Voice cloning, enhanced timestamps, cost-efficient |

### Deprecated Models

| Model | ID | Status |
|-------|-----|--------|
| Inworld TTS 1 Max | `inworld-tts-1-max` | Deprecated (retirement TBA) |
| Inworld TTS 1 | `inworld-tts-1` | Deprecated (retirement TBA) |

### Supported Languages (15)

English, Mandarin, Japanese, Korean, Russian, Italian, Spanish, Portuguese, French, German, Polish, Dutch, Hindi, Hebrew, Arabic

## LLM (Large Language Models)

Large Language Models are powerful models that can intake inputs (typically text, but certain models may also support other modalities) and generate text outputs.

Inworld provides access to hundreds of LLMs from various providers through a unified Chat Completions API.

### Model Selection

- **Direct**: Specify using `provider/model` format (e.g., `openai/gpt-5`)
- **Auto**: Set to `"auto"` for automatic selection
- **Router**: Use routers for conditional routing based on user cohorts

## Embeddings

Embeddings models convert text into high-dimensional vectors, which can be used to power intent detection, text similarity comparison, and retrieval-augmented generation (RAG).

### Available Models

| Model | Provider |
|-------|----------|
| `BAAI/bge-large-en-v1.5` | Inworld |
| `sentence-transformers/paraphrase-multilingual-mpnet-base-v2` | Inworld |
| `text-embedding-3-small` | OpenAI |

## Third-Party Provider Terms

The following providers are available, each with their own terms of service:

- Anthropic
- Cerebras
- DeepInfra
- Fireworks
- Google Vertex
- Groq
- Mistral
- OpenAI
- Tenstorrent
- XAI
