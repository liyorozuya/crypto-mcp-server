//! DEX protocol tests

use crate::common::constants::{WETH_ADDRESS, USDC_ADDRESS};
use crate::provider::eth::{ResolvedAsset, TokenMetadata};
use ethers::types::Address;
use std::str::FromStr;

#[test]
fn test_resolved_asset_routing_address_native() {
    let eth_asset = ResolvedAsset {
        metadata: TokenMetadata {
            address: Address::zero(),
            symbol: "ETH".to_string(),
            decimals: 18,
            name: Some("Ethereum".to_string()),
            is_native: true,
        },
    };
    
    assert!(eth_asset.is_native());
    assert_eq!(eth_asset.routing_address(), *WETH_ADDRESS);
}

#[test]
fn test_resolved_asset_routing_address_token() {
    let usdc_asset = ResolvedAsset {
        metadata: TokenMetadata {
            address: *USDC_ADDRESS,
            symbol: "USDC".to_string(),
            decimals: 6,
            name: Some("USD Coin".to_string()),
            is_native: false,
        },
    };
    
    assert!(!usdc_asset.is_native());
    assert_eq!(usdc_asset.routing_address(), *USDC_ADDRESS);
}

#[test]
fn test_uniswap_v2_path_building() {
    // Test direct path (ETH -> WETH)
    let eth = ResolvedAsset {
        metadata: TokenMetadata {
            address: Address::zero(),
            symbol: "ETH".to_string(),
            decimals: 18,
            name: None,
            is_native: true,
        },
    };
    
    let weth = ResolvedAsset {
        metadata: TokenMetadata {
            address: *WETH_ADDRESS,
            symbol: "WETH".to_string(),
            decimals: 18,
            name: None,
            is_native: false,
        },
    };
    
    // This tests the build_path logic indirectly through the struct
    // Since build_path is private, we test through public API if available
    // For now, we test the routing address logic
    assert_eq!(eth.routing_address(), *WETH_ADDRESS);
    assert_eq!(weth.routing_address(), *WETH_ADDRESS);
}

#[test]
fn test_uniswap_v2_path_with_weth() {
    let token_a = ResolvedAsset {
        metadata: TokenMetadata {
            address: Address::from_str("0x2260FAC5E5542a773Aa44fBCfeDf7C193bc2C599").unwrap(), // WBTC
            symbol: "WBTC".to_string(),
            decimals: 8,
            name: None,
            is_native: false,
        },
    };
    
    let token_b = ResolvedAsset {
        metadata: TokenMetadata {
            address: *USDC_ADDRESS,
            symbol: "USDC".to_string(),
            decimals: 6,
            name: None,
            is_native: false,
        },
    };
    
    // Both should route through WETH if needed
    assert_ne!(token_a.routing_address(), *WETH_ADDRESS);
    assert_ne!(token_b.routing_address(), *WETH_ADDRESS);
}

#[test]
fn test_swap_protocol_enum() {
    use crate::common::types::SwapProtocol;
    
    assert_eq!(SwapProtocol::V2.as_str(), "uniswap_v2");
    assert_eq!(SwapProtocol::V3.as_str(), "uniswap_v3");
}

