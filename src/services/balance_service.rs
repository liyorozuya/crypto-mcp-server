//! Balance query service

use crate::provider::eth::{BalanceSummary, EthereumContext, ResolvedAsset};
use crate::common::error::{Error, Result};
use ethers::types::Address;

/// Service for querying token balances
pub struct BalanceService {
    eth: std::sync::Arc<EthereumContext>,
}

impl BalanceService {
    pub fn new(eth: std::sync::Arc<EthereumContext>) -> Self {
        Self { eth }
    }

    /// Get balance for a specific asset
    pub async fn get_balance(
        &self,
        asset: &ResolvedAsset,
        owner: Address,
    ) -> Result<BalanceSummary> {
        self.eth.fetch_balance(asset, owner).await
            .map_err(|e| Error::Rpc(e.to_string()))
    }

    /// Resolve an asset identifier to ResolvedAsset
    pub async fn resolve_asset(&self, identifier: &str) -> Result<ResolvedAsset> {
        self.eth.resolve_asset(identifier).await
            .map_err(|e| Error::InvalidAddress(e.to_string()))
    }
}

