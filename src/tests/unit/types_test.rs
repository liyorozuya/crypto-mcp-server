//! Type conversion and utility tests

use crate::common::types::{SwapProtocol, QuoteCurrency, TokenInfo};
use crate::provider::eth::TokenMetadata;
use ethers::types::Address;
use std::str::FromStr;

#[test]
fn test_swap_protocol_from_str() {
    assert_eq!(SwapProtocol::try_from("v2").unwrap(), SwapProtocol::V2);
    assert_eq!(SwapProtocol::try_from("V2").unwrap(), SwapProtocol::V2);
    assert_eq!(SwapProtocol::try_from("uniswap_v2").unwrap(), SwapProtocol::V2);
    assert_eq!(SwapProtocol::try_from("uniswapv2").unwrap(), SwapProtocol::V2);
    
    assert_eq!(SwapProtocol::try_from("v3").unwrap(), SwapProtocol::V3);
    assert_eq!(SwapProtocol::try_from("V3").unwrap(), SwapProtocol::V3);
    assert_eq!(SwapProtocol::try_from("uniswap_v3").unwrap(), SwapProtocol::V3);
    assert_eq!(SwapProtocol::try_from("uniswapv3").unwrap(), SwapProtocol::V3);
    
    assert!(SwapProtocol::try_from("invalid").is_err());
}

#[test]
fn test_swap_protocol_as_str() {
    assert_eq!(SwapProtocol::V2.as_str(), "uniswap_v2");
    assert_eq!(SwapProtocol::V3.as_str(), "uniswap_v3");
}

#[test]
fn test_quote_currency_default() {
    assert_eq!(QuoteCurrency::default(), QuoteCurrency::Usd);
}

#[test]
fn test_token_info_from_token_metadata() {
    let address = Address::from_str("0xA0b86991C6218b36c1d19D4a2e9Eb0cE3606EB48").unwrap();
    let metadata = TokenMetadata {
        address,
        symbol: "USDC".to_string(),
        decimals: 6,
        name: Some("USD Coin".to_string()),
        is_native: false,
    };
    
    let token_info = TokenInfo::from(&metadata);
    assert_eq!(token_info.symbol, "USDC");
    assert_eq!(token_info.decimals, 6);
    assert_eq!(token_info.name, Some("USD Coin".to_string()));
    assert_eq!(token_info.is_native, false);
    assert!(token_info.address.starts_with("0x"));
}

#[test]
fn test_token_info_native() {
    let metadata = TokenMetadata {
        address: Address::zero(),
        symbol: "ETH".to_string(),
        decimals: 18,
        name: Some("Ethereum".to_string()),
        is_native: true,
    };
    
    let token_info = TokenInfo::from(&metadata);
    assert_eq!(token_info.symbol, "ETH");
    assert_eq!(token_info.is_native, true);
}

#[test]
fn test_decimal_to_string() {
    use crate::common::types::decimal_to_string;
    use rust_decimal::Decimal;
    
    let decimal = Decimal::new(123456789, 8);
    let result = decimal_to_string(&decimal);
    assert_eq!(result, "1.23456789");
    
    let zero = Decimal::ZERO;
    assert_eq!(decimal_to_string(&zero), "0");
}

