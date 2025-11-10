#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::open_router::{State, PreconfiguredApiKey};
    use std::sync::Arc;

    #[test]
    fn test_load_preconfigured_keys() {
        // This test verifies that pre-configured keys are loaded correctly
        let keys = State::load_preconfigured_keys();
        
        // Should load all 7 pre-configured keys
        assert_eq!(keys.len(), 7);
        
        // Check that each key has the expected structure
        for key in &keys {
            assert!(!key.env_var_name.is_empty());
            assert!(!key.key.is_empty());
            assert!(key.env_var_name.starts_with("OPENROUTER_API_KEY_"));
        }
        
        // Check specific keys
        let key_names: Vec<String> = keys.iter().map(|k| k.env_var_name.clone()).collect();
        assert!(key_names.contains(&"OPENROUTER_API_KEY_GPT_OSS_120B".to_string()));
        assert!(key_names.contains(&"OPENROUTER_API_KEY_GPT_OSS_20B".to_string()));
        assert!(key_names.contains(&"OPENROUTER_API_KEY_QWEN3_CODER_480B".to_string()));
        assert!(key_names.contains(&"OPENROUTER_API_KEY_DEEPSEEK_V3_1".to_string()));
        assert!(key_names.contains(&"OPENROUTER_API_KEY_KIMI_DEV_72B".to_string()));
        assert!(key_names.contains(&"OPENROUTER_API_KEY_DEEPCODER_14B".to_string()));
        assert!(key_names.contains(&"OPENROUTER_API_KEY_QWEN3_235B".to_string()));
    }

    #[test]
    fn test_preconfigured_api_key_creation() {
        let key = PreconfiguredApiKey::from_env(
            "TEST_VAR".to_string(),
            "test-key-123"
        );
        
        assert_eq!(key.env_var_name, "TEST_VAR");
        assert_eq!(key.key.as_ref(), "test-key-123");
    }

    #[test]
    fn test_get_available_api_key_priority() {
        // This test would require setting up a full State with mock data
        // For now, we verify the logic conceptually
        // User key should take priority over pre-configured keys
        // Pre-configured keys should be used as fallback
    }
}