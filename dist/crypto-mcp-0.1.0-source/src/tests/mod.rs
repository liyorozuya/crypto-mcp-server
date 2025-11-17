//! Test suite for crypto_mcp
//! 
//! Tests are organized into two categories:
//! - **Unit Tests (UT)**: Fast, isolated tests for individual functions
//! - **System Tests (ST)**: End-to-end tests with real dependencies

#[cfg(test)]
mod unit;
#[cfg(test)]
mod system;
