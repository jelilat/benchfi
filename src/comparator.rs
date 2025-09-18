use crate::aggregators::{Aggregator, Matcha, Odos, OneInch};
use crate::models::Quote;
use std::env;

/// Run benchmark across all configured aggregators for given params
pub async fn benchmark(sell: &str, buy: &str, sizes: &[f64], chain: u64) -> Vec<Quote> {
    let oneinch = OneInch::new(env::var("ONE_INCH_API_KEY").unwrap());
    let odos = Odos::new(env::var("ODOS_API_KEY").unwrap(), None);
    let matcha = Matcha::new(env::var("MATCHA_API_KEY").unwrap());

    let mut all_quotes: Vec<Quote> = Vec::new();

    // Loop over each trade size requested
    for size in sizes {
        // Fetch in parallel
        let (oneinch_result, odos_result, matcha_result) = (
            oneinch.get_quote(
                sell,
                buy,
                *size,
                chain,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            ),
            odos.get_quote(
                sell,
                buy,
                *size,
                chain,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            ),
            matcha.get_quote(
                sell,
                buy,
                *size,
                chain,
                Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3"),
            ),
        );

        if let Ok(q) = oneinch_result.await {
            all_quotes.push(q);
        }
        if let Ok(q) = odos_result.await {
            all_quotes.push(q);
        }
        if let Ok(q) = matcha_result.await {
            all_quotes.push(q);
        }
    }

    all_quotes
}
