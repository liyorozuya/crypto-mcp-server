//! Constants tests

use crate::common::constants;
use ethers::types::Address;
use std::str::FromStr;

#[test]
fn test_weth_address() {
    let expected = Address::from_str("0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2").unwrap();
    assert_eq!(*constants::WETH_ADDRESS, expected);
}

#[test]
fn test_usdc_address() {
    let expected = Address::from_str("0xA0b86991C6218b36c1d19D4a2e9Eb0cE3606EB48").unwrap();
    assert_eq!(*constants::USDC_ADDRESS, expected);
}

#[test]
fn test_usdt_address() {
    let expected = Address::from_str("0xdAC17F958D2ee523a2206206994597C13D831ec7").unwrap();
    assert_eq!(*constants::USDT_ADDRESS, expected);
}

#[test]
fn test_dai_address() {
    let expected = Address::from_str("0x6B175474E89094C44Da98b954EedeAC495271d0F").unwrap();
    assert_eq!(*constants::DAI_ADDRESS, expected);
}

#[test]
fn test_uniswap_v2_router_address() {
    let expected = Address::from_str("0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D").unwrap();
    assert_eq!(*constants::UNISWAP_V2_ROUTER_ADDRESS, expected);
}

#[test]
fn test_uniswap_v3_router_address() {
    let expected = Address::from_str("0xE592427A0AEce92De3Edee1F18E0157C05861564").unwrap();
    assert_eq!(*constants::UNISWAP_V3_ROUTER_ADDRESS, expected);
}

#[test]
fn test_uniswap_v3_quoter_address() {
    let expected = Address::from_str("0xb27308f9F90D607463bb33eA1BeBb41C27CE5AB6").unwrap();
    assert_eq!(*constants::UNISWAP_V3_QUOTER_ADDRESS, expected);
}

#[test]
fn test_lookup_symbol() {
    assert_eq!(
        constants::lookup_symbol("WETH"),
        Some(*constants::WETH_ADDRESS)
    );
    assert_eq!(
        constants::lookup_symbol("weth"),
        Some(*constants::WETH_ADDRESS)
    );
    assert_eq!(
        constants::lookup_symbol("USDC"),
        Some(*constants::USDC_ADDRESS)
    );
    assert_eq!(
        constants::lookup_symbol("usdc"),
        Some(*constants::USDC_ADDRESS)
    );
    assert_eq!(constants::lookup_symbol("UNKNOWN"), None);
}

#[test]
fn test_default_values() {
    assert_eq!(constants::DEFAULT_CHAIN_ID, 1);
    assert_eq!(constants::DEFAULT_SLIPPAGE_BPS, 50);
    assert_eq!(constants::DEFAULT_DEADLINE_SECONDS, 900);
    assert_eq!(constants::ETH_DECIMALS, 18);
    assert_eq!(constants::ETH_SYMBOL, "ETH");
}

