use clap::Parser;
use dotenv::dotenv;
use sagefi_aggregator::cli::Args;
use sagefi_aggregator::comparator;
use sagefi_aggregator::output::{
    export::{export_csv, export_json},
    table::print_results,
};
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let args = Args::parse();

    let quotes = comparator::benchmark(&args).await;

    // Pass detail flag
    print_results(&quotes, args.detail);

    if let Some(path) = args.export_json {
        export_json(&quotes, &path).unwrap();
    }
    if let Some(path) = args.export_csv {
        export_csv(&quotes, &path).unwrap();
    }
}
