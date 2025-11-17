//! Configuration tests

use crate::config::config::{AppConfig, ConfigError};

#[test]
fn test_config_missing_rpc_url() {
    // Clear environment
    unsafe {
        std::env::remove_var("ETH_RPC_URL");
        std::env::remove_var("CHAIN_ID");
        std::env::remove_var("DEFAULT_SLIPPAGE_BPS");
        std::env::remove_var("WALLET_PRIVATE_KEY");
    }

    let result = AppConfig::from_env();
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::MissingRpcUrl => {}
        _ => panic!("Expected MissingRpcUrl error"),
    }
}

#[test]
fn test_config_valid_minimal() {
    unsafe {
        std::env::set_var("ETH_RPC_URL", "https://example.com/rpc");
        std::env::remove_var("CHAIN_ID");
        std::env::remove_var("DEFAULT_SLIPPAGE_BPS");
        std::env::remove_var("WALLET_PRIVATE_KEY");
    }

    // Ensure CHAIN_ID is cleared before parsing
    unsafe {
        std::env::remove_var("CHAIN_ID");
    }
    // Use from_env() directly to avoid config file fallback
    let config = AppConfig::from_env().expect("should parse minimal config");
    assert_eq!(config.rpc_url, "https://example.com/rpc");
    assert_eq!(config.chain_id, 1); // default
    assert_eq!(config.default_slippage_bps, 50); // default
    assert_eq!(config.wallet_private_key, None);
}

#[test]
fn test_config_with_all_options() {
    unsafe {
        std::env::set_var("ETH_RPC_URL", "https://example.com/rpc");
        std::env::set_var("CHAIN_ID", "5");
        std::env::set_var("DEFAULT_SLIPPAGE_BPS", "100");
        std::env::set_var("WALLET_PRIVATE_KEY", "0x1234567890abcdef");
    }

    let config = AppConfig::from_env().expect("should parse full config");
    assert_eq!(config.rpc_url, "https://example.com/rpc");
    assert_eq!(config.chain_id, 5);
    assert_eq!(config.default_slippage_bps, 100);
    assert_eq!(config.wallet_private_key, Some("0x1234567890abcdef".to_string()));
}

#[test]
fn test_config_invalid_chain_id() {
    unsafe {
        std::env::set_var("ETH_RPC_URL", "https://example.com/rpc");
        std::env::set_var("CHAIN_ID", "invalid");
        std::env::remove_var("DEFAULT_SLIPPAGE_BPS");
        std::env::remove_var("WALLET_PRIVATE_KEY");
    }

    let result = AppConfig::from_env();
    assert!(result.is_err());
    match result.unwrap_err() {
        ConfigError::InvalidChainId(_) => {}
        _ => panic!("Expected InvalidChainId error"),
    }
}

#[test]
fn test_config_invalid_slippage() {
    unsafe {
        std::env::set_var("ETH_RPC_URL", "https://example.com/rpc");
        std::env::remove_var("CHAIN_ID");
        std::env::set_var("DEFAULT_SLIPPAGE_BPS", "invalid");
        std::env::remove_var("WALLET_PRIVATE_KEY");
    }

    // Use from_env() directly to avoid config file fallback
    let result = AppConfig::from_env();
    if result.is_err() {
        match result.unwrap_err() {
            ConfigError::InvalidSlippage(_) => {}
            ConfigError::InvalidChainId(_) => {
                // CHAIN_ID might have been set to invalid in previous test
                unsafe {
                    std::env::remove_var("CHAIN_ID");
                }
                let result2 = AppConfig::from_env();
                assert!(result2.is_err());
                match result2.unwrap_err() {
                    ConfigError::InvalidSlippage(_) => {}
                    _ => panic!("Expected InvalidSlippage error"),
                }
            }
            _ => panic!("Expected InvalidSlippage or InvalidChainId error"),
        }
    } else {
        panic!("Expected error for invalid slippage");
    }
}

