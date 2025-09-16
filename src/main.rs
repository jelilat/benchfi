use axum::{Json, Router, extract::Query, routing::get};
use axum_macros::debug_handler;
use serde::Deserialize;
use std::env;

mod aggregators;
mod comparator;
mod models;

use aggregators::{Matcha, Odos, OneInch};
use models::Aggregator;

#[derive(Deserialize)]
struct QuoteParams {
    token_in: String,
    token_out: String,
    amount: f64,
    chain_id: u64,
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/compare", get(compare_quotes));

    println!("Server running on http://0.0.0.0:3000");
    axum::serve(
        tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap(),
        app.into_make_service(),
    )
    .await
    .unwrap();
}

#[debug_handler]
async fn compare_quotes(Query(params): Query<QuoteParams>) -> Json<Vec<models::Quote>> {
    let oneinch = OneInch::new(env::var("ONE_INCH_API_KEY").unwrap());
    let odos = Odos::new(env::var("ODOS_API_KEY").unwrap(), None); // Ethereum mainnet
    let matcha = Matcha::new(env::var("MATCHA_API_KEY").unwrap());

    let mut quotes = Vec::new();

    // Get quotes from all aggregators in parallel
    let (oneinch_result, odos_result, matcha_result) = tokio::join!(
        oneinch.get_quote(
            &params.token_in,
            &params.token_out,
            params.amount,
            params.chain_id,
            Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3")
        ),
        odos.get_quote(
            &params.token_in,
            &params.token_out,
            params.amount,
            params.chain_id,
            Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3")
        ),
        matcha.get_quote(
            &params.token_in,
            &params.token_out,
            params.amount,
            params.chain_id,
            Some("0x66fe4806cD41BcD308c9d2f6815AEf6b2e38f9a3")
        )
    );

    if let Ok(quote) = oneinch_result {
        quotes.push(quote);
    }

    if let Ok(quote) = odos_result {
        quotes.push(quote);
    }

    if let Ok(quote) = matcha_result {
        quotes.push(quote);
    }

    Json(quotes)
}
