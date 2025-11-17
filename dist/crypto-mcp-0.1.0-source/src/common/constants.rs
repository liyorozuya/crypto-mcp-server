use ethers::types::Address;
use once_cell::sync::Lazy;
use std::{collections::HashMap, str::FromStr};

pub const ETH_SYMBOL: &str = "ETH";
pub const DEFAULT_CHAIN_ID: u64 = 1;
pub const DEFAULT_SLIPPAGE_BPS: u16 = 50;
pub const DEFAULT_DEADLINE_SECONDS: u64 = 900;
pub const ETH_DECIMALS: u32 = 18;

pub static WETH_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2").expect("valid WETH address")
});
pub static USDC_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0xA0b86991C6218b36c1d19D4a2e9Eb0cE3606EB48").expect("valid USDC address")
});
pub static USDT_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0xdAC17F958D2ee523a2206206994597C13D831ec7").expect("valid USDT address")
});
pub static DAI_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0x6B175474E89094C44Da98b954EedeAC495271d0F").expect("valid DAI address")
});

pub static UNISWAP_V2_ROUTER_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D").expect("valid router")
});
pub static UNISWAP_V3_ROUTER_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0xE592427A0AEce92De3Edee1F18E0157C05861564").expect("valid v3 router")
});
pub static UNISWAP_V3_QUOTER_ADDRESS: Lazy<Address> = Lazy::new(|| {
    Address::from_str("0xb27308f9F90D607463bb33eA1BeBb41C27CE5AB6").expect("valid quoter")
});

pub static WELL_KNOWN_TOKENS: Lazy<HashMap<String, Address>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("WETH".into(), *WETH_ADDRESS);
    map.insert("USDC".into(), *USDC_ADDRESS);
    map.insert("USDT".into(), *USDT_ADDRESS);
    map.insert("DAI".into(), *DAI_ADDRESS);
    map.insert(
        "WBTC".into(),
        Address::from_str("0x2260FAC5E5542a773Aa44fBCfeDf7C193bc2C599")
            .expect("valid WBTC address"),
    );
    map.insert(
        "LINK".into(),
        Address::from_str("0x514910771AF9Ca656af840dff83E8264EcF986CA")
            .expect("valid LINK address"),
    );
    map.insert(
        "UNI".into(),
        Address::from_str("0x1f9840a85d5aF5bf1D1762F925BDADdC4201F984")
            .expect("valid UNI address"),
    );
    map
});

pub const DEFAULT_BALANCE_TOKENS: &[&str] = &["ETH", "WETH", "USDC", "USDT", "DAI"];

pub fn lookup_symbol(symbol: &str) -> Option<Address> {
    let key = symbol.to_ascii_uppercase();
    WELL_KNOWN_TOKENS.get(&key).copied()
}
