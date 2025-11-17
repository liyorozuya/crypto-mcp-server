//! Swap transaction building service

use crate::common::constants::DEFAULT_DEADLINE_SECONDS;
use crate::dex::registry::DexRegistry;
use crate::dex::traits::SwapBuilder;
use crate::provider::eth::{ResolvedAsset, SwapQuote};
use crate::common::error::Result;
use crate::common::types::SwapProtocol;
use ethers::providers::Provider;
use ethers::providers::Http;
use ethers::types::U256;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Service for building and simulating swap transactions
pub struct SwapService {
    registry: DexRegistry,
}

impl SwapService {
    pub fn new(provider: Arc<Provider<Http>>) -> Self {
        Self {
            registry: DexRegistry::new(provider),
        }
    }

    /// Get the DEX registry for advanced protocol selection
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn registry(&self) -> &DexRegistry {
        &self.registry
    }

    /// Build a swap transaction from amount string
    pub async fn build_swap_from_amount(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount: &str,
        slippage_bps: u16,
        protocol: SwapProtocol,
        fee: Option<u32>,
        wallet: Option<ethers::types::Address>,
    ) -> Result<SwapQuote> {
        let decimals = if from.metadata.is_native {
            18u32
        } else {
            from.metadata.decimals as u32
        };
        let amount_in = self.parse_amount(amount, decimals)?;
        let deadline = self.default_deadline();
        
        self.build_swap(from, to, amount_in, slippage_bps, deadline, protocol, fee, wallet).await
    }

    /// Build a swap transaction
    pub async fn build_swap(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        slippage_bps: u16,
        deadline: u64,
        protocol: SwapProtocol,
        fee: Option<u32>,
        wallet: Option<ethers::types::Address>,
    ) -> Result<SwapQuote> {
        let mut swapper = self.registry.create_swapper(protocol)?;
        SwapBuilder::build_swap(
            swapper.as_mut(),
            from,
            to,
            amount_in,
            slippage_bps,
            deadline,
            fee,
            wallet,
        )
        .await
    }

    /// Build a swap transaction with automatic protocol selection
    ///
    /// This method will suggest the best protocol based on the token pair
    /// characteristics (e.g., stablecoin pairs prefer different protocols).
    #[allow(dead_code)] // Reserved for future automatic protocol selection features
    pub async fn build_swap_auto(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        slippage_bps: u16,
        deadline: u64,
        fee: Option<u32>,
        wallet: Option<ethers::types::Address>,
        prefer_low_gas: bool,
    ) -> Result<SwapQuote> {
        // Determine if this is a stablecoin pair
        let is_stablecoin_pair = self.is_stablecoin_pair(from, to);
        
        // Suggest best protocol
        let protocol = self
            .registry
            .suggest_protocol(is_stablecoin_pair, prefer_low_gas)
            .ok_or_else(|| {
                crate::common::error::Error::Unsupported(
                    "No suitable protocol found".to_string(),
                )
            })?;

        self.build_swap(from, to, amount_in, slippage_bps, deadline, protocol, fee, wallet)
            .await
    }

    /// Check if a token pair consists of stablecoins
    #[allow(dead_code)] // Reserved for future automatic protocol selection features
    fn is_stablecoin_pair(&self, from: &ResolvedAsset, to: &ResolvedAsset) -> bool {
        use crate::common::constants::{USDC_ADDRESS, USDT_ADDRESS, DAI_ADDRESS};
        
        let stablecoins = [*USDC_ADDRESS, *USDT_ADDRESS, *DAI_ADDRESS];
        let from_addr = from.routing_address();
        let to_addr = to.routing_address();
        
        stablecoins.contains(&from_addr) && stablecoins.contains(&to_addr)
    }

    pub fn parse_amount(&self, amount: &str, decimals: u32) -> Result<U256> {
        use ethers::utils::parse_units;
        let parsed = parse_units(amount, decimals)
            .map_err(|e| crate::common::error::Error::Amount(e.to_string()))?;
        Ok(parsed.into())
    }

    pub fn normalize_amount(&self, amount: &U256, decimals: u32) -> Result<rust_decimal::Decimal> {
        use ethers::utils::format_units;
        let formatted = format_units(*amount, decimals)
            .map_err(|e| crate::common::error::Error::Amount(e.to_string()))?;
        use std::str::FromStr;
        rust_decimal::Decimal::from_str(&formatted)
            .map_err(|e| crate::common::error::Error::Amount(e.to_string()))
    }

    pub fn default_deadline(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        now + DEFAULT_DEADLINE_SECONDS
    }
}

