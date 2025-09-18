mod aggregators;
mod cli;
mod comparator;
mod metrics;
mod models;
mod output;

use clap::Parser;
use cli::{Args, Command};
use dotenv::dotenv;
use metrics::{Metrics, serve_metrics};
use output::table::print_results;
use prometheus::Registry;
use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() {
    dotenv().ok();

    let args = Args::parse();

    match args.command {
        // One-shot benchmarking mode
        Command::Bench {
            sell,
            buy,
            sizes,
            chain,
            export_json,
            export_csv,
            detail,
        } => {
            println!("Running BenchFi benchmark for {sell} -> {buy} on chain {chain}");

            let quotes = comparator::benchmark(&sell, &buy, &sizes, chain).await;

            // Print results in CLI table
            print_results(&quotes, detail);

            // Optional JSON export
            if let Some(path) = export_json {
                if let Err(e) = output::export::export_json(&quotes, &path) {
                    eprintln!("Failed to export JSON: {e}");
                } else {
                    println!("Exported results to {path}");
                }
            }

            // Optional CSV export
            if let Some(path) = export_csv {
                if let Err(e) = output::export::export_csv(&quotes, &path) {
                    eprintln!("Failed to export CSV: {e}");
                } else {
                    println!("Exported results to {path}");
                }
            }
        }

        // Continuous server mode for Prometheus/Grafana
        Command::Serve {
            interval_secs,
            sell,
            buy,
            chain,
            sizes,
        } => {
            println!("Starting BenchFi in server mode (interval = {interval_secs}s)");
            println!("Monitoring {sell} -> {buy} on chain {chain}");

            // Create Prometheus registry + metrics
            let registry = Registry::new();
            let metrics = Metrics::new(&registry);

            // Spawn the metrics server
            tokio::spawn(async move {
                serve_metrics(registry).await;
            });

            loop {
                let quotes = comparator::benchmark(&sell, &buy, &sizes, chain).await;

                for q in quotes {
                    let pair = format!("{}-{}", sell, buy);
                    metrics
                        .outputs
                        .with_label_values(&[&q.aggregator, &pair, &q.input_amount.to_string()])
                        .set(q.output_amount);
                }

                sleep(Duration::from_secs(interval_secs)).await;
            }
        }
    }
}
