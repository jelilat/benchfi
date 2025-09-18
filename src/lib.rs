pub mod aggregators;
pub mod cli;
pub mod comparator;
pub mod models;
pub mod output;

pub use cli::Args;
pub use comparator::benchmark;
pub use output::{
    export::{export_csv, export_json},
    table::print_results,
};

#[cfg(test)]
mod integration_tests {
    use crate::aggregators::{Matcha, Odos, OneInch};
    use crate::models::Aggregator;
    use std::env;

    #[tokio::test]
    async fn test_all_aggregators_name() {
        let oneinch = OneInch::new("".to_string());
        let odos = Odos::new("".to_string(), None);
        let matcha = Matcha::new("".to_string());

        assert_eq!(oneinch.name(), "1inch");
        assert_eq!(odos.name(), "Odos");
        assert_eq!(matcha.name(), "Matcha (0x)");
    }

    #[tokio::test]
    async fn test_aggregator_trait_consistency() {
        let oneinch = OneInch::new("".to_string());
        let odos = Odos::new("".to_string(), None);
        let matcha = Matcha::new("".to_string());

        // Test that all aggregators implement the trait correctly
        assert!(!oneinch.name().is_empty());
        assert!(!odos.name().is_empty());
        assert!(!matcha.name().is_empty());

        // Each aggregator should have a unique name
        assert_ne!(oneinch.name(), odos.name());
        assert_ne!(oneinch.name(), matcha.name());
        assert_ne!(odos.name(), matcha.name());
    }

    // Integration test comparing all aggregators
    // Run with: cargo test test_compare_all_aggregators -- --ignored
    #[tokio::test]
    #[ignore]
    async fn test_compare_all_aggregators() {
        let oneinch = OneInch::new(env::var("ONE_INCH_API_KEY").unwrap());
        let odos = Odos::new(env::var("ODOS_API_KEY").unwrap(), None);
        let matcha = Matcha::new(env::var("MATCHA_API_KEY").unwrap());

        let token_in = "0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"; // ETH
        let token_out = "0xa0b86a33e6441c8c3612877c906b8b0b4c0e7c8a"; // USDC
        let amount = 0.01;

        println!("Comparing quotes for {:.3} ETH -> USDC", amount);

        // Get quote from 1inch
        match oneinch
            .get_quote(
                token_in,
                token_out,
                amount,
                1,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            )
            .await
        {
            Ok(quote) => {
                println!(
                    "1inch: {:.6} USDC, Gas: {:.0}, Net: {:.6}",
                    quote.output_amount, quote.gas_estimate, quote.net_output
                );
            }
            Err(e) => println!("1inch failed: {}", e),
        }

        // Get quote from Odos
        match odos
            .get_quote(
                token_in,
                token_out,
                amount,
                1,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            )
            .await
        {
            Ok(quote) => {
                println!(
                    "Odos: {:.6} USDC, Gas: {:.0}, Net: {:.6} USD",
                    quote.output_amount, quote.gas_estimate, quote.net_output
                );
            }
            Err(e) => println!("Odos failed: {}", e),
        }
    }
}
