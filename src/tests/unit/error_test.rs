//! Error handling tests

use crate::common::error::Error;
use crate::config::config::ConfigError;

#[test]
fn test_error_from_config_error() {
    let config_err = ConfigError::MissingRpcUrl;
    let app_err: Error = config_err.into();
    
    match app_err {
        Error::Config(msg) => {
            assert!(msg.contains("ETH_RPC_URL is required"));
        }
        _ => panic!("Expected Config error"),
    }
}

#[test]
fn test_error_display() {
    let rpc_err = Error::Rpc("connection failed".to_string());
    assert_eq!(rpc_err.to_string(), "RPC error: connection failed");

    let contract_err = Error::Contract("call reverted".to_string());
    assert_eq!(contract_err.to_string(), "Contract error: call reverted");

    let address_err = Error::InvalidAddress("0xinvalid".to_string());
    assert_eq!(address_err.to_string(), "Invalid address: 0xinvalid");

    let amount_err = Error::Amount("parse error".to_string());
    assert_eq!(amount_err.to_string(), "Amount parsing error: parse error");
}

#[test]
fn test_error_result_type() {
    use crate::common::error::Result;
    
    fn success() -> Result<String> {
        Ok("success".to_string())
    }
    
    fn failure() -> Result<String> {
        Err(Error::Rpc("test".to_string()))
    }
    
    assert!(success().is_ok());
    assert!(failure().is_err());
}

