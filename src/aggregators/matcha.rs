use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use std::env;

use crate::models::{Aggregator, Quote, RouteHop};

#[derive(Debug, Clone)]
pub struct Matcha {
    client: Client,
    api_key: String,
    base_url: String,
}

impl Matcha {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: "https://api.0x.org".to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct ZeroXQuoteResponse {
    #[serde(rename = "blockNumber")]
    block_number: String,
    #[serde(rename = "buyAmount")]
    buy_amount: String,
    #[serde(rename = "sellAmount")]
    sell_amount: String,
    #[serde(rename = "totalNetworkFee")]
    total_network_fee: String,
    route: Option<ZeroXRoute>,
    #[serde(rename = "buyToken")]
    buy_token: String,
    #[serde(rename = "sellToken")]
    sell_token: String,
}

#[derive(Debug, Deserialize)]
struct ZeroXRoute {
    fills: Vec<ZeroXFill>,
    tokens: Vec<ZeroXToken>,
}

#[derive(Debug, Deserialize)]
struct ZeroXFill {
    from: String,
    to: String,
    source: String,
    #[serde(rename = "proportionBps")]
    proportion_bps: String,
}

#[derive(Debug, Deserialize)]
struct ZeroXToken {
    address: String,
    symbol: String,
}

#[async_trait]
impl Aggregator for Matcha {
    fn name(&self) -> &'static str {
        "Matcha (0x)"
    }

    async fn get_quote(
        &self,
        token_in: &str,
        token_out: &str,
        amount: f64,
        chain_id: u64,
        wallet_address: Option<&str>,
    ) -> anyhow::Result<Quote> {
        let taker = "0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3";
        let url = format!(
            "{}/swap/allowance-holder/quote?sellAmount={}&taker={}&chainId={}&sellToken={}&buyToken={}",
            self.base_url, amount, taker, chain_id, token_in, token_out
        );

        let resp = self
            .client
            .get(&url)
            .header("0x-api-key", &self.api_key)
            .header("0x-version", "v2")
            .send()
            .await?
            .json::<serde_json::Value>()
            .await?;

        // println!("Matcha response: {:?}", resp);
        // Parse values
        let block_number = resp["blockNumber"].as_str().unwrap_or("0").parse::<u64>()?;
        let buy_amount = resp["buyAmount"].as_str().unwrap_or("0").parse::<f64>()?;
        let sell_amount = resp["sellAmount"].as_str().unwrap_or("0").parse::<f64>()?;
        let gas_fee = resp["totalNetworkFee"]
            .as_str()
            .unwrap_or("0")
            .parse::<f64>()?;

        // Parse route hops if available
        let mut route_hops: Vec<RouteHop> = vec![];
        if let Some(fills) = resp["route"]["fills"].as_array() {
            for f in fills {
                route_hops.push(RouteHop {
                    from_token: f["from"].as_str().unwrap_or_default().to_string(),
                    to_token: f["to"].as_str().unwrap_or_default().to_string(),
                    source: f["source"].as_str().unwrap_or_default().to_string(),
                    proportion_bps: f["proportionBps"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string()
                        .parse::<f64>()
                        .unwrap_or(0.0)
                        / 100.0,
                    input_amount: f["in_value"].as_f64().unwrap_or(0.0),
                    output_amount: f["out_value"].as_f64().unwrap_or(0.0),
                });
            }
        }

        Ok(Quote {
            aggregator: self.name().to_string(),
            block: block_number,
            input_token: token_in.to_string(),
            output_token: token_out.to_string(),
            input_amount: sell_amount as f64,
            output_amount: buy_amount as f64,
            gas_estimate: gas_fee / 1000000000000000000.0 as f64,
            net_output: (buy_amount as f64) - (gas_fee as f64), // TODO: Not the same currency so this is wrong
            route: route_hops,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matcha_name() {
        let aggregator = Matcha::new("test_api_key".to_string());
        assert_eq!(aggregator.name(), "Matcha (0x)");
    }

    #[test]
    fn test_matcha_new() {
        let api_key = "test_api_key_123".to_string();
        let aggregator = Matcha::new(api_key.clone());

        assert_eq!(aggregator.api_key, api_key);
        assert_eq!(aggregator.base_url, "https://api.0x.org");
    }

    #[test]
    fn test_matcha_clone() {
        let aggregator = Matcha::new("test_key".to_string());
        let cloned = aggregator.clone();

        assert_eq!(aggregator.api_key, cloned.api_key);
        assert_eq!(aggregator.base_url, cloned.base_url);
        assert_eq!(aggregator.name(), cloned.name());
    }

    // Integration test - requires real API call and API key
    // Run with: MATCHA_API_KEY=your_key cargo test test_matcha_real_quote -- --ignored
    #[tokio::test]
    #[ignore]
    async fn test_matcha_real_quote() {
        let api_key = env::var("MATCHA_API_KEY")
            .expect("MATCHA_API_KEY environment variable required for this test");

        let aggregator = Matcha::new(api_key);

        // ETH to USDC on Ethereum mainnet
        let result = aggregator
            .get_quote(
                "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee", // ETH
                "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48", // USDC
                100000000000000000000000.0,                   // 0.0001 ETH
                1,
                None, // Ethereum mainnet
            )
            .await;

        match result {
            Ok(quote) => {
                assert_eq!(quote.aggregator, "Matcha (0x)");
                assert_eq!(
                    quote.input_token,
                    "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
                );
                assert_eq!(
                    quote.output_token,
                    "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48"
                );
                assert!(quote.input_amount > 0.0);
                assert!(quote.output_amount > 0.0);
                assert!(quote.block > 0);
                println!("Real Matcha quote result: {:?}", quote);
            }
            Err(e) => {
                // API might be down, rate limited, or require valid API key
                println!("Matcha API call failed (expected in CI): {}", e);
            }
        }
    }

    #[tokio::test]
    #[ignore]
    async fn test_matcha_invalid_api_key() {
        let aggregator = Matcha::new("invalid_api_key".to_string());

        let result = aggregator
            .get_quote(
                "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
                "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48",
                0.01,
                1,
                None, // Ethereum mainnet
            )
            .await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        println!("Expected error for invalid API key: {}", error);
    }

    #[tokio::test]
    #[ignore]
    async fn test_matcha_invalid_token_address() {
        let api_key = env::var("MATCHA_API_KEY").unwrap_or_else(|_| "dummy_key".to_string());

        let aggregator = Matcha::new(api_key);

        let result = aggregator
            .get_quote(
                "invalid_address",
                "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48",
                0.01, // 0.0001 ETH
                1,
                None,
            )
            .await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        println!("Expected error for invalid token: {}", error);
    }

    #[test]
    fn test_matcha_different_api_keys() {
        let key1 = "api_key_1".to_string();
        let key2 = "api_key_2".to_string();

        let aggregator1 = Matcha::new(key1.clone());
        let aggregator2 = Matcha::new(key2.clone());

        assert_eq!(aggregator1.api_key, key1);
        assert_eq!(aggregator2.api_key, key2);
        assert_ne!(aggregator1.api_key, aggregator2.api_key);
    }
}
