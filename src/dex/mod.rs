//! DEX (Decentralized Exchange) abstraction layer
//! 
//! This module provides traits and implementations for interacting with
//! different DEX protocols (Uniswap V2, V3, etc.)
//!
//! ## Architecture
//!
//! - **traits**: Core trait definitions for DEX protocols
//! - **registry**: Centralized registry for managing multiple protocols
//! - **uniswap_v2**: Uniswap V2 implementation
//! - **uniswap_v3**: Uniswap V3 implementation

pub mod traits;
pub mod registry;
pub mod selector;
mod uniswap_v2;
mod uniswap_v3;

// Re-export implementations for use in services module (when enabled)
#[allow(unused_imports)]
pub use uniswap_v2::UniswapV2;
#[allow(unused_imports)]
pub use uniswap_v3::UniswapV3;
// Re-export registry types (reserved for future protocol selection features)
#[allow(unused_imports, dead_code)]
pub use registry::{DexRegistry, ProtocolInstance, ProtocolMetadata};
// Re-export selector types (reserved for future protocol selection features)
#[allow(unused_imports, dead_code)]
pub use selector::{ProtocolSelector, SelectionCriteria};

