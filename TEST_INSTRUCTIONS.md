# Testing Instructions for SageFi Aggregator

This document provides comprehensive testing instructions for all implemented aggregators.

## Running Tests

### Unit Tests (No API calls required)
```bash
# Run all unit tests
cargo test

# Run tests for specific aggregator
cargo test oneinch
cargo test odos  
cargo test matcha
```

### Integration Tests (Require real API calls)
```bash
# Run all integration tests (will make real API calls)
cargo test -- --ignored

# Run specific integration tests
cargo test test_oneinch_real_quote -- --ignored
cargo test test_odos_real_quote -- --ignored
cargo test test_matcha_real_quote -- --ignored

# Compare all aggregators
cargo test test_compare_all_aggregators -- --ignored
```

## Test Categories

### 1. OneInch Aggregator Tests
- ✅ **Unit Tests**: Constructor, name, API key handling
- ✅ **Integration Test**: Real API call to 1inch v6.1 endpoint
- **Features Tested**:
  - API key authentication (optional)
  - Amount conversion (ETH to wei)
  - Response parsing and error handling
  - Route construction from protocols

### 2. Odos Aggregator Tests  
- ✅ **Unit Tests**: Constructor, chain ID configuration, referral codes
- ✅ **Integration Tests**: Real API calls to Odos v3 endpoint
- **Features Tested**:
  - Multi-chain support (Ethereum, Polygon, Arbitrum)
  - Referral code handling
  - POST request with JSON body
  - Validation error handling (422 responses)
  - Anonymous quotes

### 3. Matcha (0x) Aggregator Tests
- ✅ **Unit Tests**: Constructor, API key management, cloning
- ✅ **Integration Tests**: Real API calls to 0x protocol
- **Features Tested**:
  - Required API key authentication
  - Route parsing from 0x fills
  - Gas fee estimation
  - Error handling for invalid API keys

### 4. Integration Tests
- ✅ **Cross-aggregator comparison**
- ✅ **Trait consistency verification**
- ✅ **Name uniqueness validation**

## Environment Variables for Testing

### For Matcha Tests
```bash
export MATCHA_API_KEY="your_0x_api_key_here"
```

## Sample Test Commands

### Quick Unit Test Run
```bash
cargo test --lib
```

### Test Specific Aggregator with Output
```bash
cargo test odos -- --nocapture
```

### Run Integration Tests with Environment Variables
```bash
MATCHA_API_KEY=your_key cargo test test_matcha_real_quote -- --ignored --nocapture
```

### Test All Aggregators in Parallel
```bash
cargo test test_compare_all_aggregators -- --ignored --nocapture
```

## Expected Test Results

### Unit Tests
- All unit tests should pass without network calls
- Tests validate object construction, configuration, and basic functionality

### Integration Tests  
- May fail in CI/CD environments due to API rate limits
- Should work with valid API keys and network access
- Will print actual quote results for manual verification

## Test Coverage

### What's Tested ✅
- Aggregator construction and configuration
- API key and authentication handling
- Multi-chain support (Odos)
- Error handling for invalid inputs
- Response parsing and data transformation
- Trait implementation consistency

### What's Not Tested ❌
- Network timeouts and retries
- Rate limiting behavior
- Complex routing scenarios
- Gas price fluctuations
- Token decimal variations beyond 18

## Troubleshooting

### Common Issues
1. **API Rate Limits**: Integration tests may fail due to rate limiting
2. **Missing API Keys**: Matcha tests require valid 0x API key
3. **Network Issues**: Tests may timeout on slow connections
4. **Invalid Token Addresses**: Use checksummed addresses

### Solutions
- Run integration tests with `--ignored` flag only when needed
- Set up proper API keys in environment variables
- Use smaller amounts for testing (0.01 ETH recommended)
- Check token addresses are valid and checksummed 