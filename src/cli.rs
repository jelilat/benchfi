use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "SageFi")]
#[command(about = "Benchmark DEX aggregators")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Run one-shot benchmark and print results
    Bench {
        #[arg(long)]
        sell: String,
        #[arg(long)]
        buy: String,
        #[arg(long, value_delimiter = ',')]
        sizes: Vec<f64>,
        #[arg(long, default_value_t = 1)]
        chain: u64,
        #[arg(long = "export-json")]
        export_json: Option<String>,
        #[arg(long = "export-csv")]
        export_csv: Option<String>,
        #[arg(long, default_value_t = false)]
        detail: bool,
    },

    /// Run continuous server exposing Prometheus /metrics
    Serve {
        #[arg(long, default_value_t = 30)]
        interval_secs: u64,
        #[arg(long)]
        sell: String,
        #[arg(long)]
        buy: String,
        #[arg(long, default_value_t = 1)]
        chain: u64,
        #[arg(long, default_values_t = vec![1e18], value_delimiter = ',')]
        sizes: Vec<f64>,
    },
}
