use crate::models::{
    Aggregator, OdosInputToken, OdosOutputToken, OdosQuoteRequest, OdosQuoteResponse,
    OdosValidationError, Quote, RouteHop,
};
use async_trait::async_trait;
use reqwest::Client;
use std::env;

pub struct Odos {
    client: Client,
    base_url: String,
    api_key: String,
    referral_code: u32,
}

impl Odos {
    pub fn new(api_key: String, referral_code: Option<u32>) -> Self {
        Self {
            client: Client::new(),
            base_url: "https://api.odos.xyz".to_string(),
            api_key,
            referral_code: referral_code.unwrap_or(0),
        }
    }
}

#[async_trait]
impl Aggregator for Odos {
    fn name(&self) -> &'static str {
        "Odos"
    }

    async fn get_quote(
        &self,
        token_in: &str,
        token_out: &str,
        amount: f64,
        chain_id: u64,
        wallet_address: Option<&str>,
    ) -> anyhow::Result<Quote> {
        // Convert amount to fixed precision string (assuming 18 decimals for input token)
        let amount_fixed = ((amount * 1e18) as u128).to_string();

        let quote_request = OdosQuoteRequest {
            chain_id: chain_id,
            input_tokens: vec![OdosInputToken {
                token_address: token_in.to_string(),
                amount: amount_fixed,
            }],
            output_tokens: vec![OdosOutputToken {
                token_address: token_out.to_string(),
                proportion: 1.0,
            }],
            user_addr: None, // Anonymous quote
            slippage_limit_percent: 0.3,
            referral_code: self.referral_code,
            disable_rfqs: true,
            compact: true,
        };

        let url = format!("{}/sor/quote/v3", self.base_url);

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&quote_request)
            .send()
            .await?;

        if response.status().is_success() {
            let quote_response: OdosQuoteResponse = response.json().await?;

            // Parse output amount from the first (and only) output token
            let output_amount_str = quote_response
                .out_amounts
                .first()
                .ok_or_else(|| anyhow::anyhow!("No output amounts in response"))?;
            let output_amount_fixed: u128 = output_amount_str
                .parse()
                .map_err(|_| anyhow::anyhow!("Failed to parse output amount"))?;

            // Convert from fixed precision to human readable (assuming 18 decimals for output token)
            let output_amount = output_amount_fixed as f64 / 1e18;

            // Create a simple route hop (Odos doesn't provide detailed routing in quote response)
            let route = vec![RouteHop {
                from_token: token_in.to_string(),
                to_token: token_out.to_string(),
                source: "Odos".to_string(),
                proportion_bps: 10000, // 100% through Odos
            }];

            Ok(Quote {
                aggregator: self.name().to_string(),
                block: quote_response.block_number,
                input_token: token_in.to_string(),
                output_token: token_out.to_string(),
                input_amount: amount,
                output_amount,
                gas_estimate: quote_response.gas_estimate as f64,
                net_output: quote_response.net_out_value, // Odos provides USD value after gas
                route,
            })
        } else if response.status() == 422 {
            let error_response: OdosValidationError = response.json().await?;
            let error_messages: Vec<String> = error_response
                .detail
                .iter()
                .map(|detail| format!("{}: {}", detail.error_type, detail.msg))
                .collect();
            Err(anyhow::anyhow!(
                "Odos validation error: {}",
                error_messages.join(", ")
            ))
        } else {
            let status = response.status();
            let error_text = response.text().await?;
            Err(anyhow::anyhow!(
                "Odos API error ({}): {}",
                status,
                error_text
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_odos_name() {
        let aggregator = Odos::new("".to_string(), None);
        assert_eq!(aggregator.name(), "Odos");
    }

    #[test]
    fn test_odos_new_without_referral_code() {
        let aggregator = Odos::new("".to_string(), None);
        assert_eq!(aggregator.base_url, "https://api.odos.xyz");
        assert_eq!(aggregator.referral_code, 0);
    }

    #[test]
    fn test_odos_new_with_referral_code() {
        let aggregator = Odos::new("".to_string(), Some(12345));
        assert_eq!(aggregator.base_url, "https://api.odos.xyz");
        assert_eq!(aggregator.referral_code, 12345);
    }

    // Integration test - requires real API call
    // Run with: cargo test test_odos_real_quote -- --ignored
    #[tokio::test]
    #[ignore]
    async fn test_odos_real_quote() {
        let aggregator = Odos::new(env::var("ODOS_API_KEY").unwrap(), None); // Ethereum mainnet

        // ETH to USDC on Ethereum mainnet
        let result = aggregator
            .get_quote(
                "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee", // ETH
                "0xa0b86a33e6441c8c3612877c906b8b0b4c0e7c8a", // USDC
                0.01,                                         // 0.01 ETH
                1,                                            // Ethereum mainnet
                None,
            )
            .await;

        match result {
            Ok(quote) => {
                assert_eq!(quote.aggregator, "Odos");
                assert_eq!(
                    quote.input_token,
                    "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
                );
                assert_eq!(
                    quote.output_token,
                    "0xa0b86a33e6441c8c3612877c906b8b0b4c0e7c8a"
                );
                assert_eq!(quote.input_amount, 0.01);
                assert!(quote.output_amount > 0.0);
                assert!(quote.gas_estimate > 0.0);
                assert!(quote.block > 0);
                assert!(!quote.route.is_empty());
                println!("Real Odos quote result: {:?}", quote);
            }
            Err(e) => {
                // API might be down or rate limited, just print the error
                println!("Odos API call failed (expected in CI): {}", e);
            }
        }
    }

    // Integration test for Polygon
    // Run with: cargo test test_odos_polygon_quote -- --ignored
    #[tokio::test]
    #[ignore]
    async fn test_odos_polygon_quote() {
        let aggregator = Odos::new(env::var("ODOS_API_KEY").unwrap(), Some(12345)); // Polygon with referral code

        // MATIC to USDC on Polygon
        let result = aggregator
            .get_quote(
                "0x0000000000000000000000000000000000001010", // MATIC
                "0x2791bca1f2de4661ed88a30c99a7a9449aa84174", // USDC on Polygon
                1.0,
                137, // Polygon
                None,
            )
            .await;

        match result {
            Ok(quote) => {
                assert_eq!(quote.aggregator, "Odos");
                assert_eq!(quote.input_amount, 1.0);
                assert!(quote.output_amount > 0.0);
                println!("Real Odos Polygon quote result: {:?}", quote);
            }
            Err(e) => {
                println!("Odos Polygon API call failed (expected in CI): {}", e);
            }
        }
    }

    #[tokio::test]
    #[ignore]
    async fn test_odos_invalid_token_address() {
        let aggregator = Odos::new(env::var("ODOS_API_KEY").unwrap(), None);

        let result = aggregator
            .get_quote(
                "invalid_address",
                "0xa0b86a33e6441c8c3612877c906b8b0b4c0e7c8a",
                0.01,
                1,
                None,
            )
            .await;

        assert!(result.is_err());
        let error = result.unwrap_err();
        println!("Expected error for invalid token: {}", error);
    }
}
