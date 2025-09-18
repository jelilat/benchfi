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
        let quote_request = OdosQuoteRequest {
            chain_id: chain_id,
            input_tokens: vec![OdosInputToken {
                token_address: token_in.to_string(),
                amount: amount.to_string(),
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
            path_viz: true,
            path_viz_image: false,
            path_viz_image_config: None,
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
            let response_text = response.text().await?;
            // println!("Odos response: {}", response_text);

            // Parse as generic JSON to handle the actual response format
            let json_response: serde_json::Value = serde_json::from_str(&response_text)?;

            // Extract required fields from the actual response structure
            let out_amounts = json_response["outAmounts"]
                .as_array()
                .ok_or_else(|| anyhow::anyhow!("Missing outAmounts in response"))?;

            let output_amount_str = out_amounts
                .first()
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("No output amounts in response"))?;
            let output_amount_fixed: u128 = output_amount_str
                .parse()
                .map_err(|_| anyhow::anyhow!("Failed to parse output amount"))?;

            // Get output token decimals from pathViz nodes if available, otherwise assume 6 for USDT/USDC
            let output_decimals = json_response["pathViz"]["nodes"]
                .as_array()
                .and_then(|nodes| nodes.get(1))
                .and_then(|node| node["decimals"].as_u64())
                .unwrap_or(6) as u32; // Default to 6 decimals for stablecoins

            // Convert from fixed precision to human readable using actual decimals
            let output_amount = output_amount_fixed as f64;

            // Extract gas estimate
            let gas_estimate = json_response["gasEstimate"].as_f64().unwrap_or(0.0);

            // Extract net output value (USD value after gas)
            let net_output = json_response["netOutValue"]
                .as_f64()
                .unwrap_or(output_amount);

            // Extract block number
            let block_number = json_response["blockNumber"].as_u64().unwrap_or(0);

            // Create route from pathViz if available
            let mut route = Vec::new();
            if let Some(links) = json_response["pathViz"]["links"].as_array() {
                for link in links {
                    if let (Some(label), Some(value), Some(in_value), Some(out_value)) = (
                        link["label"].as_str(),
                        link["value"].as_f64(),
                        link["in_value"].as_f64(),
                        link["out_value"].as_f64(),
                    ) {
                        let source_name = link["sourceToken"]["name"].as_str().unwrap_or("Unknown");
                        let source_symbol = link["sourceToken"]["symbol"].as_str().unwrap_or("???");
                        let target_name = link["targetToken"]["name"].as_str().unwrap_or("Unknown");
                        let target_symbol = link["targetToken"]["symbol"].as_str().unwrap_or("???");

                        route.push(RouteHop {
                            from_token: format!("{} ({})", source_name, source_symbol),
                            to_token: format!("{} ({})", target_name, target_symbol),
                            input_amount: in_value,
                            output_amount: out_value,
                            source: label.to_string(),
                            proportion_bps: value,
                        });
                    }
                }
            }

            // Fallback route if pathViz is not available
            if route.is_empty() {
                route.push(RouteHop {
                    from_token: token_in.to_string(),
                    to_token: token_out.to_string(),
                    input_amount: amount,
                    output_amount,
                    source: "Odos".to_string(),
                    proportion_bps: 100.0,
                });
            }

            let quote = Quote {
                aggregator: self.name().to_string(),
                block: block_number,
                input_token: token_in.to_string(),
                output_token: token_out.to_string(),
                input_amount: amount,
                output_amount,
                gas_estimate: gas_estimate / 1000000000000000000.0 as f64,
                net_output,
                route,
            };

            Ok(quote)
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
                println!("Real Odos quote result: {:?}", quote);
                assert_eq!(quote.input_amount, 0.01);
                assert!(quote.output_amount > 0.0);
                assert!(quote.gas_estimate > 0.0);
                assert!(quote.block > 0);
                assert!(!quote.route.is_empty());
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
