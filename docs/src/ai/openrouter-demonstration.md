# OpenRouter Pre-configured API Keys - Demonstration

This document demonstrates how the pre-configured OpenRouter API keys feature works.

## Quick Start

Users can now use OpenRouter models immediately without manual configuration:

1. **Out of the box**: All 7 pre-configured API keys are available automatically
2. **No setup required**: Users can start using AI features immediately
3. **Override support**: Users can still set their own API keys if desired

## Environment Variables

Each pre-configured key can be overridden:

```bash
# Override specific pre-configured keys
export OPENROUTER_API_KEY_GPT_OSS_120B="your-custom-key-1"
export OPENROUTER_API_KEY_QWEN3_CODER_480B="your-custom-key-2"

# Or override with the standard method
export OPENROUTER_API_KEY="your-primary-key"
```

## Key Priority

1. **User's OPENROUTER_API_KEY** (highest priority)
2. **User's configured key via UI** 
3. **Pre-configured keys** (fallback)

## Models Available

With pre-configured keys, these models are immediately available:

- **OpenAI gpt-oss-120b** - High-performance model
- **OpenAI gpt-oss-20b** - Efficient model for quick tasks
- **Qwen Qwen3 Coder 480B A35B** - Code-specialized model
- **DeepSeek DeepSeek V3.1** - Latest DeepSeek model
- **MoonshotAI Kimi Dev 72B** - Development-focused model
- **Agentica Deepcoder 14B Preview** - Lightweight coding model
- **Qwen Qwen3 235B A22B** - Balanced performance model

## User Experience

### Initial Setup (No User Configuration)
- Shows "7 pre-configured API keys available"
- Lists all available key environment variables
- Provides option to override with custom key
- Models work immediately without user action

### After User Configuration
- Shows user's configured API key
- Pre-configured keys become fallback
- User maintains full control

### Reset Behavior
- User can reset to fall back to pre-configured keys
- Environment variables continue to work as overrides

## Production Deployment

For production deployments:

1. **Default behavior**: All 7 keys work out of the box
2. **Custom deployment**: Set environment variables to override keys
3. **Monitoring**: Monitor usage across all 7 keys
4. **Rotation**: Update keys in source code or environment

## Benefits

1. **Zero friction**: Users get AI features immediately
2. **Redundancy**: Multiple keys provide reliability
3. **Flexibility**: Users can override any key
4. **Production ready**: Works for all deployed instances
5. **Backward compatible**: Existing user configurations unchanged

## Security

- Pre-configured keys are treated as production credentials
- Environment variables allow secure deployment
- User keys always take precedence
- No sensitive data in logs or UI

This implementation provides the best of both worlds: immediate functionality with user control.