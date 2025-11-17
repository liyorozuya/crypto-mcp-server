//! DEX Protocol Selector
//!
//! This module provides intelligent protocol selection based on various criteria
//! such as token pair characteristics, gas costs, and liquidity.

use crate::common::error::Error;
use crate::common::types::SwapProtocol;
use crate::dex::registry::{DexRegistry, ProtocolMetadata};
use crate::provider::eth::ResolvedAsset;
use ethers::types::U256;

/// Protocol selection criteria
#[derive(Debug, Clone)]
#[allow(dead_code)] // Reserved for future protocol selection features
pub struct SelectionCriteria {
    /// Prefer protocols optimized for stablecoins
    pub prefer_stablecoin_optimized: bool,
    /// Prefer protocols with lower gas costs
    pub prefer_low_gas: bool,
    /// Prefer protocols with better capital efficiency
    pub prefer_capital_efficiency: bool,
    /// Minimum liquidity requirement (if known)
    pub min_liquidity: Option<U256>,
    /// Maximum acceptable slippage (in basis points)
    pub max_slippage_bps: Option<u16>,
}

impl Default for SelectionCriteria {
    fn default() -> Self {
        Self {
            prefer_stablecoin_optimized: false,
            prefer_low_gas: false,
            prefer_capital_efficiency: true,
            min_liquidity: None,
            max_slippage_bps: None,
        }
    }
}

/// Protocol selector for choosing the best DEX protocol
#[allow(dead_code)] // Reserved for future protocol selection features
pub struct ProtocolSelector {
    registry: DexRegistry,
}

impl ProtocolSelector {
    /// Create a new protocol selector
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn new(registry: DexRegistry) -> Self {
        Self { registry }
    }

    /// Select the best protocol based on criteria
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn select_protocol(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        criteria: &SelectionCriteria,
    ) -> Result<SwapProtocol, Error> {
        // Check if this is a stablecoin pair
        let is_stablecoin_pair = self.is_stablecoin_pair(from, to);

        // Filter protocols based on criteria
        let candidates: Vec<&ProtocolMetadata> = self
            .registry
            .list_protocols()
            .iter()
            .filter(|p| {
                // Filter by stablecoin optimization if needed
                if criteria.prefer_stablecoin_optimized && is_stablecoin_pair {
                    return p.optimized_for_stablecoins;
                }
                true
            })
            .collect();

        if candidates.is_empty() {
            return Err(Error::Unsupported(
                "No suitable protocol found for the given criteria".to_string(),
            ));
        }

        // Score and rank protocols
        let mut scored: Vec<(&ProtocolMetadata, u32)> = candidates
            .iter()
            .map(|p| {
                let score = self.score_protocol(p, criteria, is_stablecoin_pair);
                (*p, score)
            })
            .collect();

        // Sort by score (higher is better)
        scored.sort_by(|a, b| b.1.cmp(&a.1));

        // Return the highest scoring protocol
        Ok(scored[0].0.protocol)
    }

    /// Score a protocol based on criteria
    #[allow(dead_code)] // Reserved for future protocol selection features
    fn score_protocol(
        &self,
        protocol: &ProtocolMetadata,
        criteria: &SelectionCriteria,
        is_stablecoin_pair: bool,
    ) -> u32 {
        let mut score = 100u32; // Base score

        // Gas cost scoring (lower gas = higher score)
        if criteria.prefer_low_gas {
            if let Some(gas) = protocol.typical_gas_estimate {
                // Lower gas gets higher score
                // Assuming max gas is 500k, score = 100 - (gas / 5000)
                let gas_score = 100u32.saturating_sub((gas / 5000) as u32);
                score += gas_score;
            }
        }

        // Capital efficiency scoring
        if criteria.prefer_capital_efficiency {
            match protocol.protocol {
                SwapProtocol::V3 => score += 50, // V3 has better capital efficiency
                SwapProtocol::V2 => score += 20,
            }
        }

        // Stablecoin optimization scoring
        if is_stablecoin_pair && protocol.optimized_for_stablecoins {
            score += 100;
        }

        // Multi-hop support scoring
        if protocol.supports_multi_hop {
            score += 10;
        }

        score
    }

    /// Check if a token pair consists of stablecoins
    #[allow(dead_code)] // Reserved for future protocol selection features
    fn is_stablecoin_pair(&self, from: &ResolvedAsset, to: &ResolvedAsset) -> bool {
        use crate::common::constants::{USDC_ADDRESS, USDT_ADDRESS, DAI_ADDRESS};

        let stablecoins = [*USDC_ADDRESS, *USDT_ADDRESS, *DAI_ADDRESS];
        let from_addr = from.routing_address();
        let to_addr = to.routing_address();

        stablecoins.contains(&from_addr) && stablecoins.contains(&to_addr)
    }

    /// Compare multiple protocols and return the best one
    ///
    /// This method can be extended to query actual prices from each protocol
    /// and select the one with the best price.
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub async fn compare_and_select(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        _amount_in: U256,
        criteria: &SelectionCriteria,
    ) -> Result<SwapProtocol, Error> {
        // For now, use simple selection
        // In the future, this could query prices from all protocols
        // and select the one with the best output amount
        self.select_protocol(from, to, criteria)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::eth::TokenMetadata;
    use ethers::providers::{Http, Provider};
    use ethers::types::Address;
    use std::str::FromStr;
    use std::sync::Arc;

    fn create_test_registry() -> DexRegistry {
        let provider = Arc::new(
            Provider::<Http>::try_from("https://eth.llamarpc.com").unwrap(),
        );
        DexRegistry::new(provider)
    }

    fn create_stablecoin_asset(address: Address) -> ResolvedAsset {
        ResolvedAsset {
            metadata: TokenMetadata {
                address,
                symbol: "USDC".to_string(),
                decimals: 6,
                name: Some("USD Coin".to_string()),
                is_native: false,
            },
        }
    }

    #[test]
    fn test_protocol_selection() {
        let registry = create_test_registry();
        let selector = ProtocolSelector::new(registry);

        let criteria = SelectionCriteria {
            prefer_low_gas: true,
            ..Default::default()
        };

        let from = create_stablecoin_asset(
            Address::from_str("0xA0b86991C6218b36c1d19D4a2e9Eb0cE3606EB48").unwrap(),
        );
        let to = create_stablecoin_asset(
            Address::from_str("0xdAC17F958D2ee523a2206206994597C13D831ec7").unwrap(),
        );

        let selected = selector.select_protocol(&from, &to, &criteria);
        assert!(selected.is_ok());
    }
}

