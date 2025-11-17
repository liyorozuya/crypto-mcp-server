//! Uniswap V3 implementation

use crate::common::constants::{UNISWAP_V3_QUOTER_ADDRESS, UNISWAP_V3_ROUTER_ADDRESS};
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
    UniswapV3Router,
    r#"[
        {
            "inputs":[{
                "components":[
                    {"internalType":"address","name":"tokenIn","type":"address"},
                    {"internalType":"address","name":"tokenOut","type":"address"},
                    {"internalType":"uint24","name":"fee","type":"uint24"},
                    {"internalType":"address","name":"recipient","type":"address"},
                    {"internalType":"uint256","name":"deadline","type":"uint256"},
                    {"internalType":"uint256","name":"amountIn","type":"uint256"},
                    {"internalType":"uint256","name":"amountOutMinimum","type":"uint256"},
                    {"internalType":"uint160","name":"sqrtPriceLimitX96","type":"uint160"}
                ],
                "internalType":"struct ISwapRouter.ExactInputSingleParams",
                "name":"params",
                "type":"tuple"
            }],
            "name":"exactInputSingle",
            "outputs":[{"internalType":"uint256","name":"amountOut","type":"uint256"}],
            "stateMutability":"payable",
            "type":"function"
        }
    ]"#
);

abigen!(
    UniswapV3Quoter,
    r#"[
        function quoteExactInputSingle(address tokenIn,address tokenOut,uint24 fee,uint256 amountIn,uint160 sqrtPriceLimitX96) returns (uint256 amountOut)
    ]"#
);

pub struct UniswapV3 {
    provider: Arc<Provider<Http>>,
    router: Address,
    quoter: Address,
}

impl UniswapV3 {
    pub fn new(provider: Arc<Provider<Http>>) -> Self {
        Self {
            provider,
            router: *UNISWAP_V3_ROUTER_ADDRESS,
            quoter: *UNISWAP_V3_QUOTER_ADDRESS,
        }
    }
}

#[async_trait]
impl DexProtocol for UniswapV3 {
    fn protocol_name(&self) -> &'static str {
        "uniswap_v3"
    }

    fn router_address(&self) -> Address {
        self.router
    }
}

#[async_trait]
impl PriceQuoter for UniswapV3 {
    async fn get_price_quote(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        quote_currency: QuoteCurrency,
    ) -> Result<PriceQuote, Error> {
        let fee = 3000u32; // Default 0.3% fee tier
        let quoter = UniswapV3Quoter::new(self.quoter, self.provider.clone());

        let amount_out = quoter
            .quote_exact_input_single(
                from.routing_address(),
                to.routing_address(),
                fee,
                amount_in,
                U256::zero(), // sqrtPriceLimitX96 = 0 means no limit
            )
            .call()
            .await
            .map_err(|e| Error::Contract(format!("Uniswap V3 quote failed: {}", e)))?;

        let quote_symbol = match quote_currency {
            QuoteCurrency::Eth => "ETH".to_string(),
            QuoteCurrency::Usd => "USDC".to_string(),
        };

        Ok(PriceQuote {
            protocol: SwapProtocol::V3,
            path: vec![from.routing_address(), to.routing_address()],
            amount_in,
            amount_out,
            quote_symbol,
        })
    }
}

#[async_trait]
impl SwapBuilder for UniswapV3 {
    async fn build_swap(
        &self,
        from: &ResolvedAsset,
        to: &ResolvedAsset,
        amount_in: U256,
        slippage_bps: u16,
        deadline: u64,
        fee: Option<u32>,
        wallet: Option<Address>,
    ) -> Result<SwapQuote, Error> {
        if from.metadata.is_native || to.metadata.is_native {
            return Err(Error::Unsupported(
                "Uniswap v3 swaps currently require ERC20 tokens. Wrap ETH to WETH first.".into(),
            ));
        }
        
        let fee = fee.unwrap_or(3000);
        let quoter = UniswapV3Quoter::new(self.quoter, self.provider.clone());

        // Get expected output
        let expected_out = quoter
            .quote_exact_input_single(
                from.routing_address(),
                to.routing_address(),
                fee,
                amount_in,
                U256::zero(),
            )
            .call()
            .await
            .map_err(|e| Error::Contract(format!("Uniswap V3 quote failed: {}", e)))?;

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
                from.routing_address(),
                to.routing_address(),
                amount_in,
                minimum_out,
                fee,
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
            protocol: SwapProtocol::V3,
            router: self.router,
            path: vec![from.routing_address(), to.routing_address()],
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

impl UniswapV3 {
    async fn build_and_simulate_transaction(
        &self,
        wallet: Address,
        token_in: Address,
        token_out: Address,
        amount_in: U256,
        min_amount_out: U256,
        fee: u32,
        deadline: u64,
    ) -> Result<(TypedTransaction, Option<U256>, Vec<String>), Error> {
        let router = UniswapV3Router::new(self.router, self.provider.clone());
        let params = uniswap_v3_router::ExactInputSingleParams {
            token_in,
            token_out,
            fee,
            recipient: wallet,
            deadline: U256::from(deadline),
            amount_in,
            amount_out_minimum: min_amount_out,
            sqrt_price_limit_x96: U256::zero(),
        };
        let mut call = router.exact_input_single(params);
        call.tx.set_from(wallet);

        let mut tx: TypedTransaction = call.tx.clone();
        let mut warnings = Vec::new();
        
        // Set gas limit for simulation (will be estimated)
        // Set a reasonable default gas limit for Uniswap V3 swaps
        if tx.gas().is_none() {
            tx.set_gas(U256::from(200000u64)); // Default gas limit for V3 swaps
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

