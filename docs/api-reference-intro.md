# API Reference — Introduction

## Authentication

The Inworld platform requires API key-based authentication for all requests. Two methods are supported.

### API Key Generation

1. Navigate to the Inworld Portal
2. Go to **API Keys**
3. Select **Generate new key**
4. Copy the **Basic (Base64) authorization signature**

### Basic Authentication

Use for server-side applications. The API key from the Portal is already Base64-encoded.

```
Authorization: Basic $INWORLD_API_KEY
```

> **Warning:** Do not expose your Base64 API credentials in client-side code (browsers, apps, game builds), as it may be compromised.

Store credentials as environment variables:

```bash
export INWORLD_API_KEY='your-base64-key'
```

### JWT Authentication

Recommended for client-side applications. The process:

1. Backend stores the API key and secret securely
2. Client requests a token from the backend
3. Backend generates a signed JWT using the API secret
4. Client uses the token in requests

```
Authorization: Bearer $JWT
```

See the sample Node.js application for JWT token generation implementation.

## Permission Scopes

API keys can be configured with selective write permissions:

| Scope | Affects | Operations |
|-------|---------|------------|
| **Voice API** | Voice endpoints | POST, PATCH, DELETE |
| **Router API** | Router endpoints | POST, PATCH, DELETE |

- Read operations require only basic read permissions
- Other APIs (e.g., Text-to-Speech) remain unaffected by these permission settings
