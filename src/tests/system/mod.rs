//! System Tests (ST)
//! 
//! System tests verify end-to-end functionality with real or mocked external dependencies.
//! These tests validate the complete flow from MCP tool calls to Ethereum RPC interactions.
//!
//! ## Running System Tests
//!
//! System tests are marked with `#[ignore]` by default and require:
//! - `ETH_RPC_URL` environment variable set to a valid RPC endpoint
//! - Optional: `WALLET_PRIVATE_KEY` for swap simulation tests
//!
//! To run system tests:
//! ```bash
//! # Run all tests including ignored ones
//! cargo test -- --include-ignored
//!
//! # Run only system tests
//! cargo test --test system -- --include-ignored
//! ```

// Uncomment when implementing system tests:
#[cfg(test)]
mod server_e2e_test;
