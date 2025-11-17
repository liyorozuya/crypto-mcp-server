use crate::common::constants::{DEFAULT_CHAIN_ID, DEFAULT_SLIPPAGE_BPS};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::Path};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub rpc_url: String,
    pub chain_id: u64,
    pub wallet_private_key: Option<String>,
    pub default_slippage_bps: u16,
}

#[derive(Debug, Deserialize)]
struct ConfigFile {
    pub ethereum: EthereumConfig,
}

#[derive(Debug, Deserialize)]
struct EthereumConfig {
    pub rpc_url: String,
    #[serde(default = "default_chain_id")]
    pub chain_id: u64,
    #[serde(default)]
    pub wallet_private_key: Option<String>,
    #[serde(default = "default_slippage_bps")]
    pub default_slippage_bps: u16,
}

fn default_chain_id() -> u64 {
    DEFAULT_CHAIN_ID
}

fn default_slippage_bps() -> u16 {
    DEFAULT_SLIPPAGE_BPS
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("ETH_RPC_URL is required (set environment variable or config file)")]
    MissingRpcUrl,
    #[error("invalid RPC URL: {0}")]
    InvalidRpcUrl(String),
    #[error("invalid CHAIN_ID value: {0}")]
    InvalidChainId(String),
    #[error("invalid DEFAULT_SLIPPAGE_BPS value: {0}")]
    InvalidSlippage(String),
    #[error("failed to read config file: {0}")]
    ConfigFileRead(String),
    #[error("failed to parse config file: {0}")]
    ConfigFileParse(String),
}

impl AppConfig {
    /// Load configuration from environment variables first, fallback to config file
    pub fn load() -> Result<Self, ConfigError> {
        // Try environment variables first
        if let Ok(config) = Self::from_env() {
            return Ok(config);
        }

        // Fallback to config file
        Self::from_file("config.toml")
    }

    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self, ConfigError> {
        let rpc_url = env::var("ETH_RPC_URL").map_err(|_| ConfigError::MissingRpcUrl)?;
        
        // Validate RPC URL format
        if !rpc_url.starts_with("http://") && !rpc_url.starts_with("https://") {
            return Err(ConfigError::InvalidRpcUrl(format!(
                "RPC URL must start with http:// or https://, got: {}",
                rpc_url
            )));
        }
        
        let chain_id = env::var("CHAIN_ID")
            .ok()
            .map(|value| {
                value
                    .parse::<u64>()
                    .map_err(|_| ConfigError::InvalidChainId(value.clone()))
            })
            .transpose()?
            .unwrap_or(DEFAULT_CHAIN_ID);
        let default_slippage_bps = env::var("DEFAULT_SLIPPAGE_BPS")
            .ok()
            .map(|value| {
                let parsed = value.parse::<u16>()
                    .map_err(|_| ConfigError::InvalidSlippage(value.clone()))?;
                if parsed > 10000 {
                    return Err(ConfigError::InvalidSlippage(format!(
                        "Slippage must be <= 10000 bps (100%), got: {}",
                        parsed
                    )));
                }
                Ok(parsed)
            })
            .transpose()?
            .unwrap_or(DEFAULT_SLIPPAGE_BPS);
        let wallet_private_key = env::var("WALLET_PRIVATE_KEY").ok();

        Ok(Self {
            rpc_url,
            chain_id,
            wallet_private_key,
            default_slippage_bps,
        })
    }

    /// Load configuration from TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        let content = fs::read_to_string(path)
            .map_err(|e| ConfigError::ConfigFileRead(format!("Failed to read {}: {}", path.display(), e)))?;

        let config_file: ConfigFile = toml::from_str(&content)
            .map_err(|e| ConfigError::ConfigFileParse(format!("Failed to parse {}: {}", path.display(), e)))?;

        let eth_config = config_file.ethereum;

        // Validate RPC URL format
        if !eth_config.rpc_url.starts_with("http://") && !eth_config.rpc_url.starts_with("https://") {
            return Err(ConfigError::InvalidRpcUrl(format!(
                "RPC URL must start with http:// or https://, got: {}",
                eth_config.rpc_url
            )));
        }

        // Validate slippage
        if eth_config.default_slippage_bps > 10000 {
            return Err(ConfigError::InvalidSlippage(format!(
                "Slippage must be <= 10000 bps (100%), got: {}",
                eth_config.default_slippage_bps
            )));
        }

        Ok(Self {
            rpc_url: eth_config.rpc_url,
            chain_id: eth_config.chain_id,
            wallet_private_key: eth_config.wallet_private_key,
            default_slippage_bps: eth_config.default_slippage_bps,
        })
    }
}
