//! Service layer tests

use crate::services::SwapService;
use ethers::providers::Provider;
use ethers::providers::Http;
use std::sync::Arc;

#[test]
fn test_swap_service_parse_amount() {
    // Create a dummy provider for testing
    let provider = Arc::new(
        Provider::<Http>::try_from("https://eth.llamarpc.com")
            .expect("should create provider")
    );
    let service = SwapService::new(provider);
    
    // Test parsing with 18 decimals (ETH)
    let amount = service.parse_amount("1.5", 18).expect("should parse");
    assert_eq!(amount, ethers::types::U256::from(1500000000000000000u64));
    
    // Test parsing with 6 decimals (USDC)
    let amount = service.parse_amount("100", 6).expect("should parse");
    assert_eq!(amount, ethers::types::U256::from(100000000u64));
    
    // Test parsing with 8 decimals (WBTC)
    let amount = service.parse_amount("0.5", 8).expect("should parse");
    assert_eq!(amount, ethers::types::U256::from(50000000u64));
}

#[test]
fn test_swap_service_parse_amount_invalid() {
    let provider = Arc::new(
        Provider::<Http>::try_from("https://eth.llamarpc.com")
            .expect("should create provider")
    );
    let service = SwapService::new(provider);
    
    // Test invalid input
    let result = service.parse_amount("not_a_number", 18);
    assert!(result.is_err());
}

#[test]
fn test_swap_service_normalize_amount() {
    let provider = Arc::new(
        Provider::<Http>::try_from("https://eth.llamarpc.com")
            .expect("should create provider")
    );
    let service = SwapService::new(provider);
    
    // Test normalization with 18 decimals
    let amount = ethers::types::U256::from(1500000000000000000u64);
    let normalized = service.normalize_amount(&amount, 18).expect("should normalize");
    // Decimal::to_string() includes trailing zeros, so we normalize first
    let normalized_str = normalized.normalize().to_string();
    assert_eq!(normalized_str, "1.5");
    
    // Test normalization with 6 decimals
    let amount = ethers::types::U256::from(100000000u64);
    let normalized = service.normalize_amount(&amount, 6).expect("should normalize");
    // Decimal::to_string() includes trailing zeros, so we normalize first
    let normalized_str = normalized.normalize().to_string();
    assert_eq!(normalized_str, "100");
}

#[test]
fn test_swap_service_default_deadline() {
    let provider = Arc::new(
        Provider::<Http>::try_from("https://eth.llamarpc.com")
            .expect("should create provider")
    );
    let service = SwapService::new(provider);
    
    let deadline = service.default_deadline();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    // Deadline should be approximately now + 900 seconds
    assert!(deadline > now);
    assert!(deadline <= now + 901); // Allow 1 second tolerance
}

#[test]
fn test_price_service_one_token() {
    use crate::services::PriceService;
    
    let provider = Arc::new(
        Provider::<Http>::try_from("https://eth.llamarpc.com")
            .expect("should create provider")
    );
    
    // Test one_token calculation (private method, tested indirectly)
    // We can't directly test it, but we can verify the logic through integration
    // For unit testing, we'd need to make it public or test through public API
    
    // Verify PriceService can be created
    let _service = PriceService::new(provider);
}

