use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "SageFi")]
#[command(about = "Benchmark DEX aggregators")]
pub struct Args {
    #[arg(long)]
    pub sell: String,
    #[arg(long)]
    pub buy: String,
    #[arg(long)]
    pub sizes: Vec<f64>,
    #[arg(long, default_value_t = 1)]
    pub chain: u64,
    #[arg(long = "export-json")]
    pub export_json: Option<String>,
    #[arg(long = "export-csv")]
    pub export_csv: Option<String>,

    /// Show detailed hop breakdowns
    #[arg(long, default_value_t = false)]
    pub detail: bool,
}
