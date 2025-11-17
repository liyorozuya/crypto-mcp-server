mod cache;
mod common;
mod config;
mod dex;
mod provider;
mod server;
mod services;

#[cfg(test)]
mod tests;

use crate::{config::AppConfig, provider::EthereumContext, server::CryptoMcpServer};
use anyhow::Context;
use rmcp::ServiceExt;
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let config = AppConfig::load().context("failed to load configuration")?;
    info!("Connecting to Ethereum RPC at {}", config.rpc_url);

    let eth = Arc::new(EthereumContext::new(&config).await?);
    let server = CryptoMcpServer::new(eth, config.clone());
    info!("MCP server ready. Waiting for client requests...");

    let service = server.serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;

    Ok(())
}

fn init_tracing() {
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,crypto_mcp=debug".into()),
        )
        .with_target(true)
        .finish();
    let _ = tracing::subscriber::set_global_default(subscriber);
}
