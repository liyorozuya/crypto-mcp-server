//! Configuration file tests

use crate::config::config::{AppConfig, ConfigError};
use std::fs;

#[test]
fn test_config_from_file() {
    // Create a temporary config file
    let config_content = r#"
[ethereum]
rpc_url = "https://test.example.com/rpc"
chain_id = 5
default_slippage_bps = 100
wallet_private_key = "0xtest123"
"#;
    
    let config_path = "test_config.toml";
    fs::write(config_path, config_content).expect("Failed to write test config");
    
    // Clean up environment variables
    unsafe {
        std::env::remove_var("ETH_RPC_URL");
        std::env::remove_var("CHAIN_ID");
        std::env::remove_var("DEFAULT_SLIPPAGE_BPS");
        std::env::remove_var("WALLET_PRIVATE_KEY");
    }
    
    let config = AppConfig::from_file(config_path).expect("should parse config file");
    assert_eq!(config.rpc_url, "https://test.example.com/rpc");
    assert_eq!(config.chain_id, 5);
    assert_eq!(config.default_slippage_bps, 100);
    assert_eq!(config.wallet_private_key, Some("0xtest123".to_string()));
    
    // Clean up
    fs::remove_file(config_path).ok();
}

#[test]
fn test_config_from_file_missing_file() {
    let result = AppConfig::from_file("nonexistent.toml");
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::ConfigFileRead(_) => {}
        _ => panic!("Expected ConfigFileRead error"),
    }
}

#[test]
fn test_config_from_file_invalid_toml() {
    let config_path = "invalid_config.toml";
    fs::write(config_path, "invalid toml content").expect("Failed to write test config");
    
    let result = AppConfig::from_file(config_path);
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::ConfigFileParse(_) => {}
        _ => panic!("Expected ConfigFileParse error"),
    }
    
    // Clean up
    fs::remove_file(config_path).ok();
}

#[test]
fn test_config_load_priority_env_over_file() {
    // Set environment variable first (before any config file fallback)
    unsafe {
        std::env::set_var("ETH_RPC_URL", "https://env.example.com/rpc");
        std::env::remove_var("CHAIN_ID");
        std::env::remove_var("DEFAULT_SLIPPAGE_BPS");
        std::env::remove_var("WALLET_PRIVATE_KEY");
    }
    
    // load() should use environment variable (even if config.toml exists)
    // Since from_env() succeeds, it should return immediately without reading config file
    let config = AppConfig::load().expect("should load config from env");
    assert_eq!(config.rpc_url, "https://env.example.com/rpc");
    
    // Clean up
    unsafe {
        std::env::remove_var("ETH_RPC_URL");
    }
}

