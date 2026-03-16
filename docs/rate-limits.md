# Rate Limits

## Default Rate Limits

Rate limits apply per account and are shared across your API keys.

| API | Limit |
|-----|-------|
| **TTS — Synthesize Speech** | 100 requests per second |
| **TTS — Clone Voice** | 5 requests per minute |
| **LLM** | 25 requests per second (some models may have additional limits) |
| **Embeddings** | 50 requests per second |
| **STT (Speech-to-Text)** | 50 audio chunks per second |

These thresholds accommodate many interactive use cases, including applications with thousands of concurrent users.

## Requesting Higher Limits

1. Navigate to the **Inworld Portal** Billing section (accessible via profile icon)
2. Select **Increase rate limit** and provide details about your expected usage growth and justification
3. Submit for review — typically expect a response within 48 hours

## Important Notes

- Rate limits apply per account and are shared across your API keys
- Unusually high requests may need additional lead time and mutual commitments, since physical GPU capacity may need to be reserved to support sustained throughput
