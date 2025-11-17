//! DEX protocol traits for extensibility

use crate::common::error::Error;
use crate::common::types::QuoteCurrency;
use async_trait::async_trait;
use ethers::types::{Address, U256};

// Re-export types for convenience
pub use crate::provider::eth::{PriceQuote, ResolvedAsset, SimulationDetails, SwapQuote};

/// Trait for DEX protocol implementations
#[async_trait]
pub trait DexProtocol: Send + Sync {
    /// Get the protocol name
    #[allow(dead_code)] // Reserved for future protocol introspection features
    fn protocol_name(&self) -> &'static str {
        "unknown"
    }
    
    /// Get the router address for this protocol
    #[allow(dead_code)] // Reserved for future protocol introspection features
    fn router_address(&self) -> Address {
        Address::zero()
    }
    
    /// Check if this protocol supports price quoting
    #[allow(dead_code)] // Reserved for future protocol introspection features
    fn supports_quoting(&self) -> bool {
        true
    }
    
    /// Check if this protocol supports swap building
    #[allow(dead_code)] // Reserved for future protocol introspection features
    fn supports_swapping(&self) -> bool {
        true
    }
}

/// Trait for protocols that support price quoting
#[async_trait]
pub trait PriceQuoter: DexProtocol {
    /// Get a price quote for swapping tokens
    async fn get_price_quote(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        quote_currency: QuoteCurrency,
    ) -> Result<PriceQuote, Error>;
}

/// Trait for protocols that support building swap transactions
#[async_trait]
pub trait SwapBuilder: DexProtocol {
    /// Build a swap transaction (simulation only, not broadcast)
    async fn build_swap(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        slippage_bps: u16,
        deadline: u64,
        fee: Option<u32>,
        wallet: Option<Address>,
    ) -> Result<SwapQuote, Error>;
}

