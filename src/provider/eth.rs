use crate::{
    cache::Cache,
    config::AppConfig,
    common::constants::{self, ETH_DECIMALS, ETH_SYMBOL, WETH_ADDRESS},
    common::types::SwapProtocol,
};
use ethers::{
    contract::{ContractError, abigen},
    core::types::transaction::eip2718::TypedTransaction,
    prelude::*,
    providers::{Http, Provider},
    utils::format_units,
};
use rust_decimal::Decimal;
use std::{
    str::FromStr,
    sync::Arc,
    time::Duration,
};
use thiserror::Error;
use tracing::instrument;

abigen!(
    Erc20,
    r#"[
        function balanceOf(address) view returns (uint256)
        function decimals() view returns (uint8)
        function symbol() view returns (string)
        function name() view returns (string)
    ]"#
);


#[derive(Debug, Error)]
pub enum EthereumError {
    #[error("rpc error: {0}")]
    Provider(String),
    #[error("contract call failed: {0}")]
    Contract(String),
    #[error("invalid address: {0}")]
    InvalidAddress(String),
    #[error("wallet private key is required for this operation")]
    #[allow(dead_code)] // Reserved for future wallet operations
    MissingWallet,
    #[error("wallet error: {0}")]
    #[allow(dead_code)] // Reserved for future wallet operations
    Wallet(String),
    #[error("amount parsing error: {0}")]
    Amount(String),
    #[error("simulation error: {0}")]
    #[allow(dead_code)] // Reserved for future simulation features
    Simulation(String),
    #[error("unsupported feature: {0}")]
    #[allow(dead_code)] // Reserved for future feature detection
    Unsupported(String),
}

impl From<ProviderError> for EthereumError {
    fn from(err: ProviderError) -> Self {
        EthereumError::Provider(err.to_string())
    }
}

impl From<ContractError<Provider<Http>>> for EthereumError {
    fn from(err: ContractError<Provider<Http>>) -> Self {
        EthereumError::Contract(err.to_string())
    }
}

impl From<ethers::utils::ConversionError> for EthereumError {
    fn from(err: ethers::utils::ConversionError) -> Self {
        EthereumError::Amount(err.to_string())
    }
}

impl From<rust_decimal::Error> for EthereumError {
    fn from(err: rust_decimal::Error) -> Self {
        EthereumError::Amount(err.to_string())
    }
}

#[derive(Clone, Debug)]
pub struct TokenMetadata {
    pub address: Address,
    pub symbol: String,
    pub decimals: u8,
    pub name: Option<String>,
    pub is_native: bool,
}

#[derive(Clone, Debug)]
pub struct ResolvedAsset {
    pub metadata: TokenMetadata,
}

impl ResolvedAsset {
    pub fn is_native(&self) -> bool {
        self.metadata.is_native
    }

    pub fn routing_address(&self) -> Address {
        if self.is_native() {
            *WETH_ADDRESS
        } else {
            self.metadata.address
        }
    }
}

#[derive(Clone, Debug)]
pub struct BalanceSummary {
    pub raw: U256,
    pub normalized: Decimal,
}

#[derive(Clone, Debug)]
pub struct SimulationDetails {
    pub transaction: TypedTransaction,
    pub estimated_gas: Option<U256>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SwapQuote {
    pub protocol: SwapProtocol,
    pub router: Address,
    pub path: Vec<Address>,
    pub amount_in: U256,
    pub expected_amount_out: U256,
    pub minimum_amount_out: U256,
    pub deadline: u64,
    pub details: SimulationDetails,
}

#[derive(Clone, Debug)]
pub struct PriceQuote {
    pub protocol: SwapProtocol,
    pub path: Vec<Address>,
    pub amount_in: U256,
    pub amount_out: U256,
    pub quote_symbol: String,
}

#[derive(Clone)]
pub struct EthereumContext {
    provider: Arc<Provider<Http>>,
    metadata_cache: Arc<crate::cache::MemoryCache<Address, TokenMetadata>>,
    wallet: Option<LocalWallet>,
}

impl EthereumContext {
    pub async fn new(config: &AppConfig) -> Result<Self, EthereumError> {
        let provider = Provider::<Http>::try_from(config.rpc_url.as_str())
            .map_err(|err| EthereumError::Provider(err.to_string()))?
            .interval(Duration::from_millis(200));
        let provider = Arc::new(provider);
        let wallet = if let Some(key) = &config.wallet_private_key {
            // Support both "0x..." and plain hex formats
            let key_hex = if key.starts_with("0x") || key.starts_with("0X") {
                key.trim_start_matches("0x").trim_start_matches("0X")
            } else {
                key
            };
            let wallet = LocalWallet::from_str(key_hex)
                .map_err(|err| EthereumError::Amount(format!("Invalid private key: {}", err)))?;
            Some(wallet.with_chain_id(config.chain_id))
        } else {
            None
        };

        // Create cache with 1 hour TTL and max 1000 entries
        // Token metadata rarely changes, so 1 hour is reasonable
        let cache = Arc::new(
            crate::cache::MemoryCache::with_ttl(
                Duration::from_secs(3600), // 1 hour TTL
                Some(1000),                // Max 1000 token metadata entries
            )
        );

        Ok(Self {
            provider,
            metadata_cache: cache,
            wallet,
        })
    }

    pub fn provider(&self) -> Arc<Provider<Http>> {
        Arc::clone(&self.provider)
    }

    pub fn wallet_address(&self) -> Option<Address> {
        self.wallet.as_ref().map(|wallet| wallet.address())
    }

    #[allow(dead_code)] // Reserved for future wallet operations
    pub fn wallet(&self) -> Option<&LocalWallet> {
        self.wallet.as_ref()
    }

    /// Sign a transaction for simulation purposes
    /// Note: This signs the transaction but does not broadcast it
    #[allow(dead_code)] // Reserved for future transaction signing features
    pub async fn sign_transaction(
        &self,
        tx: &mut TypedTransaction,
    ) -> Result<(), EthereumError> {
        if let Some(wallet) = &self.wallet {
            // Set chain_id if not already set
            if tx.chain_id().is_none() {
                tx.set_chain_id(wallet.chain_id());
            }
            // Set nonce if not already set
            if tx.nonce().is_none() {
                let nonce = self
                    .provider
                    .get_transaction_count(wallet.address(), None)
                    .await
                    .map_err(|e| EthereumError::Provider(format!("Failed to get nonce: {}", e)))?;
                tx.set_nonce(nonce);
            }
            // Set gas price if not already set
            if tx.gas_price().is_none() {
                let gas_price = self
                    .provider
                    .get_gas_price()
                    .await
                    .map_err(|e| EthereumError::Provider(format!("Failed to get gas price: {}", e)))?;
                tx.set_gas_price(gas_price);
            }
            // Sign the transaction
            let _signed = wallet
                .sign_transaction(tx)
                .await
                .map_err(|e| EthereumError::Wallet(format!("Failed to sign transaction: {}", e)))?;
            // Note: We don't need to return the signed tx for simulation
            // The simulation uses eth_call which doesn't require a signature
        }
        Ok(())
    }

    #[instrument(skip(self))]
    pub async fn resolve_asset(&self, identifier: &str) -> Result<ResolvedAsset, EthereumError> {
        if identifier.eq_ignore_ascii_case(ETH_SYMBOL)
            || identifier.eq_ignore_ascii_case("0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee")
        {
            let metadata = TokenMetadata {
                address: Address::zero(),
                symbol: ETH_SYMBOL.to_string(),
                decimals: ETH_DECIMALS as u8,
                name: Some("Ether".to_string()),
                is_native: true,
            };
            return Ok(ResolvedAsset { metadata });
        }

        if let Some(addr) = constants::lookup_symbol(identifier) {
            let metadata = self.get_token_metadata(addr).await?;
            return Ok(ResolvedAsset { metadata });
        }

        let address = Address::from_str(identifier)
            .map_err(|_| EthereumError::InvalidAddress(identifier.to_string()))?;
        let metadata = self.get_token_metadata(address).await?;

        Ok(ResolvedAsset { metadata })
    }


    pub async fn get_token_metadata(&self, token: Address) -> Result<TokenMetadata, EthereumError> {
        // Check cache first
        if let Some(meta) = self.metadata_cache.get(&token).await {
            return Ok(meta);
        }

        // Fetch real token metadata from on-chain contract calls
        let contract = Erc20::new(token, self.provider());
        let decimals = contract
            .decimals()
            .call()
            .await
            .map_err(|e| EthereumError::Contract(format!("Failed to fetch decimals: {}", e)))?;
        let symbol = contract
            .symbol()
            .call()
            .await
            .map_err(|e| EthereumError::Contract(format!("Failed to fetch symbol: {}", e)))?;
        let name = contract
            .name()
            .call()
            .await
            .ok();

        let metadata = TokenMetadata {
            address: token,
            symbol,
            decimals,
            name,
            is_native: false,
        };

        // Store in cache
        self.metadata_cache.set(token, metadata.clone()).await;

        Ok(metadata)
    }

    #[instrument(skip(self))]
    pub async fn fetch_balance(
        &self,
        asset: &ResolvedAsset,
        owner: Address,
    ) -> Result<BalanceSummary, EthereumError> {
        let raw = if asset.metadata.is_native {
            self.provider.get_balance(owner, None).await?
        } else {
            let contract = Erc20::new(asset.metadata.address, self.provider());
            contract.balance_of(owner).call().await?
        };
        self.normalize_balance(raw, asset.metadata.decimals as u32)
    }

    pub fn normalize_balance(
        &self,
        raw: U256,
        decimals: u32,
    ) -> Result<BalanceSummary, EthereumError> {
        let formatted = format_units(raw, decimals)?;
        let normalized = Decimal::from_str(&formatted)?;
        Ok(BalanceSummary { raw, normalized })
    }

}

