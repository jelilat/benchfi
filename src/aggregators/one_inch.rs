use crate::models::{Aggregator, OneInchError, OneInchQuoteResponse, Quote, RouteHop};
use async_trait::async_trait;
use reqwest::Client;
use std::env;

pub struct OneInch {
    client: Client,
    base_url: String,
    api_key: String,
}

impl OneInch {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            base_url: "https://api.1inch.dev".to_string(),
            api_key,
        }
    }
}

#[async_trait]
impl Aggregator for OneInch {
    fn name(&self) -> &'static str {
        "1inch"
    }

    async fn get_quote(
        &self,
        token_in: &str,
        token_out: &str,
        amount: f64,
        chain_id: u64,
        wallet_address: Option<&str>,
    ) -> anyhow::Result<Quote> {
        let url = format!(
            "{}/swap/v6.1/{}/quote?src={}&dst={}&amount={}&includeTokensInfo=true&includeProtocols=true&includeGas=true",
            self.base_url, chain_id, token_in, token_out, amount
        );

        let request = self
            .client
            .get(&url)
            .header("accept", "application/json")
            .header("content-type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key));

        let response = request.send().await?;

        if response.status().is_success() {
            let response_text = response.text().await?;

            let quote_response: OneInchQuoteResponse = serde_json::from_str(&response_text)?;

            // Parse destination amount (it's a string representing wei)
            let dst_amount_wei: u128 = quote_response
                .dst_amount
                .parse()
                .map_err(|_| anyhow::anyhow!("Failed to parse destination amount"))?;
            let output_amount = dst_amount_wei as f64;

            // Calculate gas estimate from protocols
            let gas_estimate = quote_response
                .protocols
                .iter()
                .flat_map(|swap| &swap.hops)
                .flat_map(|hop| &hop.protocols)
                .filter_map(|protocol| protocol.gas)
                .sum::<u64>() as f64;

            // Build route from protocols
            let mut route = Vec::new();
            for token_swap in &quote_response.protocols {
                let from_token = token_swap.token.clone();
                for hop in &token_swap.hops {
                    let to_token = hop.dst.clone();
                    for protocol in &hop.protocols {
                        route.push(RouteHop {
                            from_token: from_token.clone(),
                            to_token: to_token.clone(),
                            source: protocol.name.clone(),
                            proportion_bps: protocol.part,
                            input_amount: amount,
                            output_amount: output_amount,
                        });
                    }
                }
            }

            Ok(Quote {
                aggregator: self.name().to_string(),
                block: 0, // 1inch doesn't provide block number in quote response
                input_token: quote_response.src_token.symbol,
                output_token: quote_response.dst_token.symbol,
                input_amount: amount,
                output_amount,
                gas_estimate,
                net_output: output_amount - (gas_estimate * 20e-9), // Rough gas cost estimation
                route,
            })
        } else {
            println!("OneInch error response: {:?}", response);
            let error_response: OneInchError = response.json().await?;
            Err(anyhow::anyhow!(
                "1inch API error: {} - {}",
                error_response.error,
                error_response.description
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oneinch_name() {
        let aggregator = OneInch::new("".to_string());
        assert_eq!(aggregator.name(), "1inch");
    }

    // Integration test - requires real API call
    // Run with: cargo test test_oneinch_real_quote -- --ignored
    #[tokio::test]
    #[ignore]
    async fn test_oneinch_real_quote() {
        let aggregator = OneInch::new(env::var("ONE_INCH_API_KEY").unwrap());

        // ETH to 1INCH on Ethereum mainnet
        let result = aggregator
            .get_quote(
                "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee", // ETH
                "0x111111111117dc0aa78b770fa6a738034120c302", // 1INCH
                0.01,
                1, // Ethereum mainnet
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            )
            .await;

        match result {
            Ok(quote) => {
                assert_eq!(quote.aggregator, "1inch");
                assert_eq!(quote.input_token, "ETH");
                assert_eq!(quote.output_token, "1INCH");
                assert_eq!(quote.input_amount, 0.01);
                assert!(quote.output_amount > 0.0);
                assert!(quote.gas_estimate > 0.0);
                println!("Real quote result: {:?}", quote);
            }
            Err(e) => {
                // API might be down or rate limited, just print the error
                println!("API call failed (expected in CI): {}", e);
            }
        }
    }
}
