//! Unified error handling

use thiserror::Error;

/// Application-wide error type
#[derive(Debug, Error)]
pub enum Error {
    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Contract error: {0}")]
    Contract(String),

    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("Wallet error: {0}")]
    #[allow(dead_code)] // Reserved for future wallet operations
    Wallet(String),

    #[error("Amount parsing error: {0}")]
    Amount(String),

    #[error("Simulation error: {0}")]
    Simulation(String),

    #[error("Unsupported feature: {0}")]
    Unsupported(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Cache error: {0}")]
    #[allow(dead_code)] // Reserved for future cache operations
    Cache(String),

    #[error("DEX protocol error: {0}")]
    #[allow(dead_code)] // Reserved for future DEX protocol operations
    Dex(String),
}

impl From<ethers::providers::ProviderError> for Error {
    fn from(err: ethers::providers::ProviderError) -> Self {
        Error::Rpc(err.to_string())
    }
}

impl From<ethers::contract::ContractError<ethers::providers::Provider<ethers::providers::Http>>> for Error {
    fn from(err: ethers::contract::ContractError<ethers::providers::Provider<ethers::providers::Http>>) -> Self {
        Error::Contract(err.to_string())
    }
}

impl From<ethers::utils::ConversionError> for Error {
    fn from(err: ethers::utils::ConversionError) -> Self {
        Error::Amount(err.to_string())
    }
}

impl From<rust_decimal::Error> for Error {
    fn from(err: rust_decimal::Error) -> Self {
        Error::Amount(err.to_string())
    }
}

impl From<crate::config::config::ConfigError> for Error {
    fn from(err: crate::config::config::ConfigError) -> Self {
        Error::Config(err.to_string())
    }
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, Error>;

