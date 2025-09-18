use crate::aggregators::{Aggregator, Matcha, Odos, OneInch};
use crate::cli::Args;
use crate::models::Quote;
use std::env;

/// Run benchmark across all configured aggregators for the given Args
pub async fn benchmark(args: &Args) -> Vec<Quote> {
    let oneinch = OneInch::new(env::var("ONE_INCH_API_KEY").unwrap());
    let odos = Odos::new(env::var("ODOS_API_KEY").unwrap(), None);
    let matcha = Matcha::new(env::var("MATCHA_API_KEY").unwrap());

    let mut all_quotes: Vec<Quote> = Vec::new();

    // Loop over each trade size requested
    for size in &args.sizes {
        // Fetch in parallel
        let (oneinch_result, odos_result, matcha_result) = tokio::join!(
            oneinch.get_quote(
                &args.sell.as_str(),
                &args.buy.as_str(),
                *size,
                args.chain,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"), // taker
            ),
            odos.get_quote(
                &args.sell.as_str(),
                &args.buy.as_str(),
                *size,
                args.chain,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            ),
            matcha.get_quote(
                &args.sell.as_str(),
                &args.buy.as_str(),
                *size,
                args.chain,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            ),
        );

        if let Ok(q) = oneinch_result {
            all_quotes.push(q);
        }
        if let Ok(q) = odos_result {
            all_quotes.push(q);
        }
        if let Ok(q) = matcha_result {
            all_quotes.push(q);
        }
    }

    all_quotes
}
