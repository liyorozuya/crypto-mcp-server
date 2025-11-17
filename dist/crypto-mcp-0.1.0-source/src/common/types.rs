use crate::provider::eth::TokenMetadata;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GetBalanceRequest {
    pub wallet_address: String,
    #[serde(default)]
    pub token_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TokenBalance {
    pub token: TokenInfo,
    pub raw_balance: String,
    pub normalized_balance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GetBalanceResponse {
    pub balances: Vec<TokenBalance>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TokenPriceRequest {
    pub token: String,
    #[serde(default)]
    pub quote: Option<QuoteCurrency>,
    #[serde(default)]
    pub protocol: Option<String>,
    #[serde(default)]
    pub fee: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum QuoteCurrency {
    Eth,
    Usd,
}

impl Default for QuoteCurrency {
    fn default() -> Self {
        QuoteCurrency::Usd
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TokenPriceResponse {
    pub base_token: TokenInfo,
    pub quote_token: String,
    pub amount_in: String,
    pub amount_out: String,
    pub price: String,
    pub protocol: String,
    pub route: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SwapTokensRequest {
    pub from_token: String,
    pub to_token: String,
    pub amount: String,
    #[serde(default)]
    pub slippage_bps: Option<u16>,
    #[serde(default)]
    pub protocol: Option<String>,
    #[serde(default)]
    pub fee: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SwapProtocol {
    V2,
    V3,
}

impl SwapProtocol {
    pub fn as_str(&self) -> &'static str {
        match self {
            SwapProtocol::V2 => "uniswap_v2",
            SwapProtocol::V3 => "uniswap_v3",
        }
    }
}

impl TryFrom<&str> for SwapProtocol {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.to_ascii_lowercase().as_str() {
            "v2" | "uniswap_v2" | "uniswapv2" => Ok(SwapProtocol::V2),
            "v3" | "uniswap_v3" | "uniswapv3" => Ok(SwapProtocol::V3),
            other => Err(format!("unsupported swap protocol: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SwapSimulationResponse {
    pub protocol: String,
    pub router: String,
    pub from_token: TokenInfo,
    pub to_token: TokenInfo,
    pub amount_in: String,
    pub expected_amount_out: String,
    pub minimum_amount_out: String,
    pub slippage_bps: u16,
    pub deadline: u64,
    pub route: Vec<String>,
    #[serde(default)]
    pub estimated_gas: Option<String>,
    #[serde(default)]
    pub gas_price: Option<String>,
    #[serde(default)]
    pub estimated_fee_native: Option<String>,
    pub transaction: SimulatedTransaction,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SimulatedTransaction {
    pub from: String,
    pub to: String,
    pub data: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TokenInfo {
    pub address: String,
    pub symbol: String,
    pub decimals: u8,
    #[serde(default)]
    pub name: Option<String>,
    pub is_native: bool,
}

impl From<&TokenMetadata> for TokenInfo {
    fn from(value: &TokenMetadata) -> Self {
        Self {
            address: format!("{:#x}", value.address),
            symbol: value.symbol.clone(),
            decimals: value.decimals,
            name: value.name.clone(),
            is_native: value.is_native,
        }
    }
}

pub fn decimal_to_string(value: &Decimal) -> String {
    value.normalize().to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GetServerInfoResponse {
    pub chain_id: u64,
    pub default_slippage_bps: u16,
    pub wallet_address: Option<String>,
    pub wallet_configured: bool,
    pub supported_protocols: Vec<String>,
}
