//! Uniswap V2 implementation

use crate::common::constants::{UNISWAP_V2_ROUTER_ADDRESS, WETH_ADDRESS};
use crate::dex::traits::{DexProtocol, PriceQuoter, SwapBuilder, PriceQuote, ResolvedAsset, SimulationDetails, SwapQuote};
use crate::common::error::Error;
use crate::common::types::{QuoteCurrency, SwapProtocol};
use async_trait::async_trait;
use ethers::{
    contract::abigen,
    core::types::transaction::eip2718::TypedTransaction,
    prelude::*,
    types::{Address, Bytes, U256},
};
use std::sync::Arc;

abigen!(
    UniswapV2Router,
    r#"[
        function getAmountsOut(uint256 amountIn, address[] memory path) view returns (uint256[])
        function swapExactTokensForTokens(uint256 amountIn,uint256 amountOutMin,address[] calldata path,address to,uint256 deadline) returns (uint256[] memory)
        function swapExactTokensForETH(uint256 amountIn,uint256 amountOutMin,address[] calldata path,address to,uint256 deadline) returns (uint256[] memory)
        function swapExactETHForTokens(uint256 amountOutMin,address[] calldata path,address to,uint256 deadline) payable returns (uint256[] memory)
    ]"#
);

pub struct UniswapV2 {
    provider: Arc<Provider<Http>>,
    router: Address,
}

impl UniswapV2 {
    pub fn new(provider: Arc<Provider<Http>>) -> Self {
        Self {
            provider,
            router: *UNISWAP_V2_ROUTER_ADDRESS,
        }
    }

    fn build_path(from: &ResolvedAsset, to: &ResolvedAsset) -> Vec<Address> {
        let start = from.routing_address();
        let end = to.routing_address();
        if start == end {
            return vec![start, end];
        }
        if start == *WETH_ADDRESS || end == *WETH_ADDRESS {
            vec![start, end]
        } else {
            vec![start, *WETH_ADDRESS, end]
        }
    }
}

#[async_trait]
impl DexProtocol for UniswapV2 {
    fn protocol_name(&self) -> &'static str {
        "uniswap_v2"
    }

    fn router_address(&self) -> Address {
        self.router
    }
}

#[async_trait]
impl PriceQuoter for UniswapV2 {
    async fn get_price_quote(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        quote_currency: QuoteCurrency,
    ) -> Result<PriceQuote, Error> {
        let path = Self::build_path(from, to);
        let router = UniswapV2Router::new(self.router, self.provider.clone());
        
        let amounts = router
            .get_amounts_out(amount_in, path.clone())
            .call()
            .await
            .map_err(|e| Error::Contract(format!("Uniswap V2 quote failed: {}", e)))?;

        let amount_out = *amounts.last().ok_or_else(|| {
            Error::Contract("Invalid quote response from Uniswap V2".to_string())
        })?;

        let quote_symbol = match quote_currency {
            QuoteCurrency::Eth => "ETH".to_string(),
            QuoteCurrency::Usd => "USDC".to_string(),
        };

        Ok(PriceQuote {
            protocol: SwapProtocol::V2,
            path,
            amount_in,
            amount_out,
            quote_symbol,
        })
    }
}

#[async_trait]
impl SwapBuilder for UniswapV2 {
    async fn build_swap(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        slippage_bps: u16,
        deadline: u64,
        _fee: Option<u32>,
        wallet: Option<Address>,
    ) -> Result<SwapQuote, Error> {
        let path = Self::build_path(from, to);
        let router = UniswapV2Router::new(self.router, self.provider.clone());

        // Get expected output
        let amounts = router
            .get_amounts_out(amount_in, path.clone())
            .call()
            .await
            .map_err(|e| Error::Contract(format!("Uniswap V2 quote failed: {}", e)))?;

        let expected_out = *amounts.last().ok_or_else(|| {
            Error::Contract("Invalid quote response".to_string())
        })?;

        // Calculate minimum output with slippage
        let slippage_multiplier = U256::from(10000 - slippage_bps);
        let minimum_out = expected_out
            .checked_mul(slippage_multiplier)
            .and_then(|v| v.checked_div(U256::from(10000)))
            .ok_or_else(|| Error::Amount("Slippage calculation overflow".to_string()))?;

        // Build and simulate transaction if wallet is provided
        let (transaction, estimated_gas, warnings) = if let Some(wallet_addr) = wallet {
            self.build_and_simulate_transaction(
                wallet_addr,
                &path,
                amount_in,
                minimum_out,
                from.metadata.is_native,
                to.metadata.is_native,
                deadline,
            )
            .await?
        } else {
            (
                TypedTransaction::default(),
                None,
                vec!["Wallet not provided, transaction not simulated".to_string()],
            )
        };

        Ok(SwapQuote {
            protocol: SwapProtocol::V2,
            router: self.router,
            path,
            amount_in,
            expected_amount_out: expected_out,
            minimum_amount_out: minimum_out,
            deadline,
            details: SimulationDetails {
                transaction,
                estimated_gas,
                warnings,
            },
        })
    }
}

impl UniswapV2 {
    async fn build_and_simulate_transaction(
        &self,
        wallet: Address,
        path: &[Address],
        amount_in: U256,
        min_amount_out: U256,
        from_native: bool,
        to_native: bool,
        deadline: u64,
    ) -> Result<(TypedTransaction, Option<U256>, Vec<String>), Error> {
        let router = UniswapV2Router::new(self.router, self.provider.clone());
        let deadline_u256 = U256::from(deadline);
        
        let mut call = if from_native {
            let mut c = router.swap_exact_eth_for_tokens(
                min_amount_out,
                path.to_vec(),
                wallet,
                deadline_u256,
            );
            c.tx.set_value(amount_in);
            c
        } else if to_native {
            router.swap_exact_tokens_for_eth(
                amount_in,
                min_amount_out,
                path.to_vec(),
                wallet,
                deadline_u256,
            )
        } else {
            router.swap_exact_tokens_for_tokens(
                amount_in,
                min_amount_out,
                path.to_vec(),
                wallet,
                deadline_u256,
            )
        };
        call.tx.set_from(wallet);

        let mut tx: TypedTransaction = call.tx.clone().into();
        let mut warnings = Vec::new();
        
        // Set gas limit for simulation (will be estimated)
        // Set a reasonable default gas limit for Uniswap V2 swaps
        if tx.gas().is_none() {
            tx.set_gas(U256::from(300000u64)); // Default gas limit for swaps
        }
        
        // Simulate the transaction using eth_call (doesn't require signature)
        // This simulates the swap execution without broadcasting
        if let Err(err) = self.try_call(&tx).await {
            warnings.push(format!("Swap simulation reverted: {}. This may indicate insufficient balance, allowance, or liquidity.", err));
        }
        
        // Estimate gas using real RPC call
        // This provides accurate gas estimation for the transaction
        let estimated_gas = match self.provider.estimate_gas(&tx, None).await {
            Ok(value) => Some(value),
            Err(err) => {
                warnings.push(format!("Gas estimation failed: {}. Transaction may revert.", err));
                None
            }
        };

        Ok((tx, estimated_gas, warnings))
    }

    /// Simulate transaction execution using eth_call
    /// This executes the transaction against the current state without broadcasting
    async fn try_call(&self, tx: &TypedTransaction) -> Result<Bytes, Error> {
        self.provider
            .call(tx, None)
            .await
            .map_err(|err| Error::Simulation(format!("Transaction simulation failed: {}", err)))
    }
}

