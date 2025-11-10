# OpenRouter Pre-configured API Keys

This document describes the implementation of pre-configured OpenRouter API keys for Zed.

## Overview

The OpenRouter provider now supports pre-configured API keys that are available by default without requiring user configuration. This enables production deployments where users can immediately start using AI features without manual API key setup.

## Implementation Details

### Pre-configured Keys

Seven pre-configured API keys are defined:

1. **OPENROUTER_API_KEY_GPT_OSS_120B**: OpenAI gpt-oss-120b model
2. **OPENROUTER_API_KEY_GPT_OSS_20B**: OpenAI gpt-oss-20b model  
3. **OPENROUTER_API_KEY_QWEN3_CODER_480B**: Qwen Qwen3 Coder 480B A35B model
4. **OPENROUTER_API_KEY_DEEPSEEK_V3_1**: DeepSeek DeepSeek V3.1 model
5. **OPENROUTER_API_KEY_KIMI_DEV_72B**: MoonshotAI Kimi Dev 72B model
6. **OPENROUTER_API_KEY_DEEPCODER_14B**: Agentica Deepcoder 14B Preview model
7. **OPENROUTER_API_KEY_QWEN3_235B**: Qwen Qwen3 235B A22B model

### Key Priority System

The API key resolution follows this priority order:

1. **User-configured API key** (via settings UI or OPENROUTER_API_KEY env var)
2. **Pre-configured API keys** (fallback when no user key is configured)

This ensures that:
- Users can override any pre-configured key with their own
- Pre-configured keys provide seamless out-of-the-box experience
- Existing user configurations take precedence

### Environment Variable Override

Each pre-configured key can be overridden by setting the corresponding environment variable:

```bash
export OPENROUTER_API_KEY_GPT_OSS_120B="your-custom-key"
export OPENROUTER_API_KEY_GPT_OSS_20B="your-custom-key"
# ... etc for other keys
```

If an environment variable is set and non-empty, it will be used instead of the hardcoded value.

### Configuration UI Updates

The OpenRouter configuration interface now shows:

1. **No keys configured**: Shows setup instructions (original behavior)
2. **Pre-configured keys available**: Shows count and list of available keys, with option to override
3. **User key configured**: Shows user's configured key with reset option (original behavior)

### Code Changes

#### New Structures

- `PreconfiguredApiKey`: Represents a single pre-configured API key with its source
- `State.preconfigured_keys`: Vector storing all available pre-configured keys

#### Key Methods

- `State::load_preconfigured_keys()`: Loads pre-configured keys from environment or hardcoded values
- `State::get_available_api_key()`: Returns best available API key based on priority
- `State::is_authenticated()`: Updated to consider pre-configured keys

#### UI Updates

- `ConfigurationView::render()`: Enhanced to show pre-configured key status
- Removed `should_render_editor()` method and inlined logic

## Testing

Unit tests verify:
- All 7 pre-configured keys are loaded correctly
- Key structure and naming conventions
- Environment variable override functionality

## Security Considerations

- Pre-configured keys are stored in source code and should be treated as sensitive
- Environment variables allow secure override in production deployments
- User keys always take precedence to maintain privacy and control

## Deployment

For production deployment:
1. Set environment variables to override hardcoded keys if needed
2. Ensure all 7 keys have sufficient credits/quotas
3. Monitor usage and rotate keys as needed

The system provides immediate functionality while maintaining user control and security.