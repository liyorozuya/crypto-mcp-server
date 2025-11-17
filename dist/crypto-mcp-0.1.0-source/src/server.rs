use crate::{
    config::AppConfig,
    common::constants::{DEFAULT_BALANCE_TOKENS, ETH_DECIMALS},
    provider::{EthereumContext, ResolvedAsset},
    services::{BalanceService, PriceService, SwapService},
    common::types::{
        GetBalanceRequest, GetBalanceResponse, GetServerInfoResponse, QuoteCurrency,
        SimulatedTransaction, SwapProtocol, SwapSimulationResponse, SwapTokensRequest,
        TokenBalance, TokenInfo, TokenPriceRequest, TokenPriceResponse, decimal_to_string,
    },
};
use ethers::{
    providers::Middleware,
    types::{Address, U256, transaction::eip2718::TypedTransaction},
};
use rmcp::{
    handler::server::{router::tool::ToolRouter, tool::Parameters, wrapper::Json},
    tool, tool_handler, tool_router,
};
use rust_decimal::Decimal;
use std::{collections::HashSet, str::FromStr, sync::Arc};

type ToolResult<T> = Result<Json<T>, String>;

#[derive(Clone)]
pub struct CryptoMcpServer {
    tool_router: ToolRouter<Self>,
    eth: Arc<EthereumContext>,
    balance_service: Arc<BalanceService>,
    price_service: Arc<PriceService>,
    swap_service: Arc<SwapService>,
    config: AppConfig,
}

#[tool_handler(router = self.tool_router)]
impl rmcp::ServerHandler for CryptoMcpServer {}

#[tool_router(router = tool_router)]
impl CryptoMcpServer {
    pub fn new(eth: Arc<EthereumContext>, config: AppConfig) -> Self {
        let provider = eth.provider();
        Self {
            tool_router: Self::tool_router(),
            eth: Arc::clone(&eth),
            balance_service: Arc::new(BalanceService::new(Arc::clone(&eth))),
            price_service: Arc::new(PriceService::new(provider.clone())),
            swap_service: Arc::new(SwapService::new(provider)),
            config,
        }
    }

    #[tool(
        name = "get_server_info",
        description = "Return configuration details about this MCP service"
    )]
    pub async fn get_server_info(&self) -> ToolResult<GetServerInfoResponse> {
        let wallet_address = self.eth.wallet_address().map(|addr| format!("{:#x}", addr));
        let response = GetServerInfoResponse {
            chain_id: self.config.chain_id,
            default_slippage_bps: self.config.default_slippage_bps,
            wallet_configured: wallet_address.is_some(),
            wallet_address,
            supported_protocols: vec![
                SwapProtocol::V2.as_str().to_string(),
                SwapProtocol::V3.as_str().to_string(),
            ],
        };
        Ok(Json(response))
    }

    #[tool(
        name = "get_balance",
        description = "Fetch ETH or ERC20 balances for a wallet address"
    )]
    pub async fn get_balance(
        &self,
        params: Parameters<GetBalanceRequest>,
    ) -> ToolResult<GetBalanceResponse> {
        let wallet = parse_address(&params.0.wallet_address)?;
        let targets: Vec<String> = if let Some(token) = &params.0.token_address {
            vec![token.clone()]
        } else {
            DEFAULT_BALANCE_TOKENS
                .iter()
                .map(|value| value.to_string())
                .collect()
        };

        // Deduplicate targets
        let mut seen = HashSet::new();
        let unique_targets: Vec<String> = targets
            .into_iter()
            .filter(|id| seen.insert(id.to_ascii_lowercase()))
            .collect();

        // Parallelize balance queries using futures::join_all
        use futures::future;
        let balance_futures: Vec<_> = unique_targets
            .iter()
            .map(|identifier| {
                let balance_service = Arc::clone(&self.balance_service);
                let identifier = identifier.clone();
                async move {
                    let asset = balance_service
                        .resolve_asset(&identifier)
                        .await
                        .map_err(to_string)?;
                    let summary = balance_service
                        .get_balance(&asset, wallet)
                        .await
                        .map_err(to_string)?;
                    Ok::<_, String>((asset, summary))
                }
            })
            .collect();

        // Execute all queries in parallel
        let results = future::join_all(balance_futures).await;
        
        // Collect successful results and track failures
        let mut balances = Vec::new();
        let mut failed_count = 0;
        for result in results {
            match result {
                Ok((asset, summary)) => {
                    balances.push(build_token_balance(&asset, summary));
                }
                Err(e) => {
                    failed_count += 1;
                    // Log error but continue with other balances
                    tracing::warn!("Failed to fetch balance: {}", e);
                }
            }
        }

        // If all queries failed, return an error
        if balances.is_empty() && failed_count > 0 {
            return Err(format!("Failed to fetch balances for all {} tokens", failed_count));
        }

        Ok(Json(GetBalanceResponse { balances }))
    }

    #[tool(
        name = "get_token_price",
        description = "Return the current price of a token in USD or ETH using on-chain liquidity"
    )]
    pub async fn get_token_price(
        &self,
        params: Parameters<TokenPriceRequest>,
    ) -> ToolResult<TokenPriceResponse> {
        let asset = self
            .balance_service
            .resolve_asset(&params.0.token)
            .await
            .map_err(to_string)?;
        let quote_currency = params.0.quote.unwrap_or_default();
        let quote = self
            .price_service
            .get_price_quote(&asset, quote_currency)
            .await
            .map_err(to_string)?;

        let amount_in_decimal = self
            .swap_service
            .normalize_amount(
                &quote.amount_in,
                if asset.metadata.is_native {
                    ETH_DECIMALS
                } else {
                    asset.metadata.decimals as u32
                },
            )
            .map_err(to_string)?;

        let quote_decimals = match quote_currency {
            QuoteCurrency::Eth => ETH_DECIMALS,
            QuoteCurrency::Usd => 6,
        };
        let amount_out_decimal = self
            .swap_service
            .normalize_amount(&quote.amount_out, quote_decimals)
            .map_err(to_string)?;

        let price = if amount_in_decimal.is_zero() {
            Decimal::ZERO
        } else {
            amount_out_decimal / amount_in_decimal
        };

        let response = TokenPriceResponse {
            base_token: TokenInfo::from(&asset.metadata),
            quote_token: quote.quote_symbol.clone(),
            amount_in: decimal_to_string(&amount_in_decimal),
            amount_out: decimal_to_string(&amount_out_decimal),
            price: decimal_to_string(&price),
            protocol: quote.protocol.as_str().to_string(),
            route: quote
                .path
                .iter()
                .map(|address| format!("{:#x}", address))
                .collect(),
        };

        Ok(Json(response))
    }

    #[tool(
        name = "swap_tokens",
        description = "Build and simulate a Uniswap swap transaction without broadcasting it"
    )]
    pub async fn swap_tokens(
        &self,
        params: Parameters<SwapTokensRequest>,
    ) -> ToolResult<SwapSimulationResponse> {
        let from_asset = self
            .balance_service
            .resolve_asset(&params.0.from_token)
            .await
            .map_err(to_string)?;
        let to_asset = self
            .balance_service
            .resolve_asset(&params.0.to_token)
            .await
            .map_err(to_string)?;

        let protocol = params
            .0
            .protocol
            .as_deref()
            .map(SwapProtocol::try_from)
            .transpose()
            .map_err(to_string)?
            .unwrap_or(SwapProtocol::V2);
        let slippage_bps = params
            .0
            .slippage_bps
            .unwrap_or(self.config.default_slippage_bps);
        
        // Validate slippage (must be < 100%)
        if slippage_bps >= 10000 {
            return Err(format!("Invalid slippage: {} bps (must be < 10000, i.e., < 100%)", slippage_bps));
        }

        let wallet = self.eth.wallet_address();
        let quote = self
            .swap_service
            .build_swap_from_amount(
                &from_asset,
                &to_asset,
                &params.0.amount,
                slippage_bps,
                protocol,
                params.0.fee,
                wallet,
            )
            .await
            .map_err(to_string)?;

        let amount_in_decimal = self
            .swap_service
            .normalize_amount(
                &quote.amount_in,
                if from_asset.metadata.is_native {
                    ETH_DECIMALS
                } else {
                    from_asset.metadata.decimals as u32
                },
            )
            .map_err(to_string)?;
        let expected_out_decimal = self
            .swap_service
            .normalize_amount(
                &quote.expected_amount_out,
                if to_asset.metadata.is_native {
                    ETH_DECIMALS
                } else {
                    to_asset.metadata.decimals as u32
                },
            )
            .map_err(to_string)?;
        let min_out_decimal = self
            .swap_service
            .normalize_amount(
                &quote.minimum_amount_out,
                if to_asset.metadata.is_native {
                    ETH_DECIMALS
                } else {
                    to_asset.metadata.decimals as u32
                },
            )
            .map_err(to_string)?;

        let crate::provider::eth::SimulationDetails {
            transaction,
            estimated_gas: estimated_gas_raw,
            warnings,
        } = quote.details;
        let gas_price_value = self.eth.provider().get_gas_price().await.ok();
        let estimated_gas_str = estimated_gas_raw.as_ref().map(|value| value.to_string());
        let gas_price_str = if let Some(price) = gas_price_value {
            let normalized = self
                .swap_service
                .normalize_amount(&price, ETH_DECIMALS)
                .map_err(to_string)?;
            Some(decimal_to_string(&normalized))
        } else {
            None
        };
        let estimated_fee_native =
            if let (Some(price), Some(gas)) = (gas_price_value, estimated_gas_raw) {
                let fee = price.saturating_mul(gas);
                let normalized = self
                    .swap_service
                    .normalize_amount(&fee, ETH_DECIMALS)
                    .map_err(to_string)?;
                Some(decimal_to_string(&normalized))
            } else {
                None
            };

        let response = SwapSimulationResponse {
            protocol: quote.protocol.as_str().to_string(),
            router: format!("{:#x}", quote.router),
            from_token: TokenInfo::from(&from_asset.metadata),
            to_token: TokenInfo::from(&to_asset.metadata),
            amount_in: decimal_to_string(&amount_in_decimal),
            expected_amount_out: decimal_to_string(&expected_out_decimal),
            minimum_amount_out: decimal_to_string(&min_out_decimal),
            slippage_bps,
            deadline: quote.deadline,
            route: quote
                .path
                .iter()
                .map(|value| format!("{:#x}", value))
                .collect(),
            estimated_gas: estimated_gas_str,
            gas_price: gas_price_str,
            estimated_fee_native,
            transaction: describe_transaction(&transaction),
            warnings,
        };

        Ok(Json(response))
    }
}

fn build_token_balance(asset: &ResolvedAsset, summary: crate::provider::eth::BalanceSummary) -> TokenBalance {
    TokenBalance {
        token: TokenInfo::from(&asset.metadata),
        raw_balance: summary.raw.to_string(),
        normalized_balance: decimal_to_string(&summary.normalized),
    }
}

fn parse_address(value: &str) -> Result<Address, String> {
    Address::from_str(value).map_err(|_| format!("invalid wallet address: {value}"))
}

fn describe_transaction(tx: &TypedTransaction) -> SimulatedTransaction {
    let from = tx
        .from()
        .map(|addr| format!("{:#x}", addr))
        .unwrap_or_else(|| "0x0".into());
    let to = tx
        .to()
        .and_then(|target| target.as_address())
        .map(|addr| format!("{:#x}", addr))
        .unwrap_or_else(|| "0x0".into());
    let data = tx
        .data()
        .map(|payload| format!("0x{}", hex::encode(payload)))
        .unwrap_or_else(|| "0x".into());
    let value = tx.value().cloned().unwrap_or_else(U256::zero);

    SimulatedTransaction {
        from,
        to,
        data,
        value: value.to_string(),
    }
}

fn to_string<E: std::fmt::Display>(err: E) -> String {
    err.to_string()
}
