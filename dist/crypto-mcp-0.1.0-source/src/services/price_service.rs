//! Price query service

use crate::common::constants::{USDC_ADDRESS, WETH_ADDRESS};
use crate::dex::registry::DexRegistry;
use crate::dex::traits::PriceQuoter;
use crate::provider::eth::ResolvedAsset;
use crate::common::error::Result;
use crate::common::types::{QuoteCurrency, SwapProtocol};
use ethers::providers::Provider;
use ethers::providers::Http;
use ethers::types::U256;
use std::sync::Arc;

/// Service for querying token prices
pub struct PriceService {
    registry: DexRegistry,
}

impl PriceService {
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

    /// Get price quote for a token in USD or ETH
    pub async fn get_price_quote(
        &self,
        base: &ResolvedAsset,
        quote_currency: QuoteCurrency,
    ) -> Result<crate::provider::eth::PriceQuote> {
        let amount_in = Self::one_token(base.metadata.decimals as u32);
        
        match quote_currency {
            QuoteCurrency::Eth => {
                if base.metadata.is_native {
                    return Ok(crate::provider::eth::PriceQuote {
                        protocol: SwapProtocol::V2,
                        path: vec![base.routing_address(), *WETH_ADDRESS],
                        amount_in,
                        amount_out: amount_in,
                        quote_symbol: "ETH".into(),
                    });
                }
                let to_eth = ResolvedAsset {
                    metadata: crate::provider::eth::TokenMetadata {
                        address: *WETH_ADDRESS,
                        symbol: "WETH".into(),
                        decimals: 18,
                        name: Some("Wrapped Ether".into()),
                        is_native: false,
                    },
                };
                let mut quoter = self.registry.create_quoter(SwapProtocol::V2)?;
                PriceQuoter::get_price_quote(quoter.as_mut(), base, &to_eth, amount_in, quote_currency).await
            }
            QuoteCurrency::Usd => {
                if base.routing_address() == *USDC_ADDRESS {
                    return Ok(crate::provider::eth::PriceQuote {
                        protocol: SwapProtocol::V2,
                        path: vec![*USDC_ADDRESS],
                        amount_in,
                        amount_out: amount_in,
                        quote_symbol: "USD".into(),
                    });
                }
                let to_usdc = ResolvedAsset {
                    metadata: crate::provider::eth::TokenMetadata {
                        address: *USDC_ADDRESS,
                        symbol: "USDC".into(),
                        decimals: 6,
                        name: Some("USD Coin".into()),
                        is_native: false,
                    },
                };
                let mut quoter = self.registry.create_quoter(SwapProtocol::V2)?;
                PriceQuoter::get_price_quote(quoter.as_mut(), base, &to_usdc, amount_in, quote_currency).await
            }
        }
    }

    fn one_token(decimals: u32) -> U256 {
        U256::exp10(decimals as usize)
    }
}

