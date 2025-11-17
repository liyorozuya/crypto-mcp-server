//! DEX Protocol Registry
//!
//! This module provides a centralized registry for managing multiple DEX protocols,
//! enabling easy discovery, selection, and instantiation of protocols.

use crate::common::error::Error;
use crate::common::types::SwapProtocol;
use crate::dex::traits::{PriceQuoter, SwapBuilder};
use crate::dex::{UniswapV2, UniswapV3};
use ethers::providers::Provider;
use ethers::providers::Http;
use ethers::types::Address;
use std::sync::Arc;

/// Protocol metadata describing capabilities and characteristics
#[derive(Debug, Clone)]
#[allow(dead_code)] // Reserved for future protocol selection features
pub struct ProtocolMetadata {
    /// Protocol identifier
    pub protocol: SwapProtocol,
    /// Human-readable name
    pub name: &'static str,
    /// Protocol version
    pub version: &'static str,
    /// Router contract address
    pub router_address: Address,
    /// Whether this protocol supports price quoting
    pub supports_quoting: bool,
    /// Whether this protocol supports swap building
    pub supports_swapping: bool,
    /// Default fee tier (in basis points, e.g., 30 = 0.3%)
    pub default_fee_bps: Option<u32>,
    /// Supported fee tiers (for protocols like Uniswap V3)
    pub supported_fees: Vec<u32>,
    /// Whether this protocol is optimized for stablecoins
    pub optimized_for_stablecoins: bool,
    /// Whether this protocol supports multi-hop routing
    pub supports_multi_hop: bool,
    /// Typical gas cost estimate
    pub typical_gas_estimate: Option<u64>,
}

/// DEX Protocol Registry
///
/// Manages all available DEX protocols and provides factory methods
/// for creating protocol instances.
pub struct DexRegistry {
    provider: Arc<Provider<Http>>,
    protocols: Vec<ProtocolMetadata>,
}

impl DexRegistry {
    /// Create a new registry with all available protocols
    pub fn new(provider: Arc<Provider<Http>>) -> Self {
        let mut registry = Self {
            provider,
            protocols: Vec::new(),
        };
        registry.register_all();
        registry
    }

    /// Register all available protocols
    fn register_all(&mut self) {
        // Uniswap V2
        self.protocols.push(ProtocolMetadata {
            protocol: SwapProtocol::V2,
            name: "Uniswap V2",
            version: "2.0",
            router_address: *crate::common::constants::UNISWAP_V2_ROUTER_ADDRESS,
            supports_quoting: true,
            supports_swapping: true,
            default_fee_bps: Some(30), // 0.3%
            supported_fees: vec![30], // Only 0.3% fee tier
            optimized_for_stablecoins: false,
            supports_multi_hop: true,
            typical_gas_estimate: Some(150_000),
        });

        // Uniswap V3
        self.protocols.push(ProtocolMetadata {
            protocol: SwapProtocol::V3,
            name: "Uniswap V3",
            version: "3.0",
            router_address: *crate::common::constants::UNISWAP_V3_ROUTER_ADDRESS,
            supports_quoting: true,
            supports_swapping: true,
            default_fee_bps: Some(30), // 0.3%
            supported_fees: vec![5, 30, 100, 500, 3000, 10000], // Multiple fee tiers
            optimized_for_stablecoins: false,
            supports_multi_hop: true,
            typical_gas_estimate: Some(200_000),
        });
    }

    /// Get metadata for a specific protocol
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn get_metadata(&self, protocol: SwapProtocol) -> Option<&ProtocolMetadata> {
        self.protocols.iter().find(|p| p.protocol == protocol)
    }

    /// Get all registered protocols
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn list_protocols(&self) -> &[ProtocolMetadata] {
        &self.protocols
    }

    /// Get protocols that support price quoting
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn quoters(&self) -> Vec<&ProtocolMetadata> {
        self.protocols
            .iter()
            .filter(|p| p.supports_quoting)
            .collect()
    }

    /// Get protocols that support swap building
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn swappers(&self) -> Vec<&ProtocolMetadata> {
        self.protocols
            .iter()
            .filter(|p| p.supports_swapping)
            .collect()
    }

    /// Create a price quoter instance for a protocol
    pub fn create_quoter(&self, protocol: SwapProtocol) -> Result<Box<dyn PriceQuoter>, Error> {
        match protocol {
            SwapProtocol::V2 => {
                let v2 = UniswapV2::new(self.provider.clone());
                Ok(Box::new(v2))
            }
            SwapProtocol::V3 => {
                let v3 = UniswapV3::new(self.provider.clone());
                Ok(Box::new(v3))
            }
        }
    }

    /// Create a swap builder instance for a protocol
    pub fn create_swapper(&self, protocol: SwapProtocol) -> Result<Box<dyn SwapBuilder>, Error> {
        match protocol {
            SwapProtocol::V2 => {
                let v2 = UniswapV2::new(self.provider.clone());
                Ok(Box::new(v2))
            }
            SwapProtocol::V3 => {
                let v3 = UniswapV3::new(self.provider.clone());
                Ok(Box::new(v3))
            }
        }
    }

    /// Create a protocol instance (implements both PriceQuoter and SwapBuilder)
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn create_protocol(&self, protocol: SwapProtocol) -> Result<ProtocolInstance, Error> {
        let metadata = self
            .get_metadata(protocol)
            .ok_or_else(|| Error::Contract(format!("Unknown protocol: {:?}", protocol)))?;

        Ok(ProtocolInstance {
            protocol,
            metadata: metadata.clone(),
            quoter: if metadata.supports_quoting {
                Some(self.create_quoter(protocol)?)
            } else {
                None
            },
            swapper: if metadata.supports_swapping {
                Some(self.create_swapper(protocol)?)
            } else {
                None
            },
        })
    }

    /// Find the best protocol for a given use case
    ///
    /// This is a simple heuristic - in production, you might want to:
    /// - Query prices from all protocols
    /// - Compare gas costs
    /// - Consider liquidity depth
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn suggest_protocol(
        &self,
        is_stablecoin_pair: bool,
        prefer_low_gas: bool,
    ) -> Option<SwapProtocol> {
        if is_stablecoin_pair {
            // For stablecoins, prefer protocols optimized for low slippage
            // (In the future, this could be Curve)
            Some(SwapProtocol::V2)
        } else if prefer_low_gas {
            // Prefer V2 for lower gas costs
            self.protocols
                .iter()
                .min_by_key(|p| p.typical_gas_estimate.unwrap_or(u64::MAX))
                .map(|p| p.protocol)
        } else {
            // Default to V3 for better capital efficiency
            Some(SwapProtocol::V3)
        }
    }
}

/// A protocol instance with both quoter and swapper capabilities
#[allow(dead_code)] // Reserved for future protocol selection features
pub struct ProtocolInstance {
    pub protocol: SwapProtocol,
    pub metadata: ProtocolMetadata,
    pub quoter: Option<Box<dyn PriceQuoter>>,
    pub swapper: Option<Box<dyn SwapBuilder>>,
}

impl ProtocolInstance {
    /// Get the protocol name
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn name(&self) -> &'static str {
        self.metadata.name
    }

    /// Check if this instance supports quoting
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn can_quote(&self) -> bool {
        self.quoter.is_some()
    }

    /// Check if this instance supports swapping
    #[allow(dead_code)] // Reserved for future protocol selection features
    pub fn can_swap(&self) -> bool {
        self.swapper.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ethers::providers::Http;

    fn create_test_provider() -> Arc<Provider<Http>> {
        // Use a dummy URL for testing - actual tests would use a mock
        Arc::new(Provider::<Http>::try_from("https://eth.llamarpc.com").unwrap())
    }

    #[test]
    fn test_registry_creation() {
        let provider = create_test_provider();
        let registry = DexRegistry::new(provider);
        assert!(!registry.list_protocols().is_empty());
    }

    #[test]
    fn test_protocol_metadata() {
        let provider = create_test_provider();
        let registry = DexRegistry::new(provider);

        let v2_meta = registry.get_metadata(SwapProtocol::V2);
        assert!(v2_meta.is_some());
        let v2_meta = v2_meta.unwrap();
        assert_eq!(v2_meta.name, "Uniswap V2");
        assert_eq!(v2_meta.version, "2.0");
        assert!(v2_meta.supports_quoting);
        assert!(v2_meta.supports_swapping);

        let v3_meta = registry.get_metadata(SwapProtocol::V3);
        assert!(v3_meta.is_some());
        let v3_meta = v3_meta.unwrap();
        assert_eq!(v3_meta.name, "Uniswap V3");
        assert!(v3_meta.supports_quoting);
        assert!(v3_meta.supports_swapping);
    }

    #[test]
    fn test_protocol_creation() {
        let provider = create_test_provider();
        let registry = DexRegistry::new(provider);

        let instance = registry.create_protocol(SwapProtocol::V2);
        assert!(instance.is_ok());
        let instance = instance.unwrap();
        assert!(instance.can_quote());
        assert!(instance.can_swap());
    }

    #[test]
    fn test_suggest_protocol() {
        let provider = create_test_provider();
        let registry = DexRegistry::new(provider);

        // Test stablecoin pair suggestion
        let suggested = registry.suggest_protocol(true, false);
        assert!(suggested.is_some());

        // Test low gas preference
        let suggested = registry.suggest_protocol(false, true);
        assert!(suggested.is_some());
    }
}

