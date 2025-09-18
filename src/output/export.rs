use crate::models::Quote;
use anyhow::Result;
use csv::Writer;
use std::fs;

pub fn export_json(quotes: &[Quote], path: &str) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(quotes)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn export_csv(quotes: &[Quote], path: &str) -> Result<()> {
    let mut writer = Writer::from_path(path)?;
    writer.write_record(&[
        "Aggregator",
        "Input",
        "Output",
        "Gas",
        "Net",
        "Hops",
        "Hop Count",
    ])?;

    for quote in quotes {
        let hop_path: String = quote
            .route
            .iter()
            .map(|h| format!("{}→{}", h.from_token, h.to_token))
            .collect::<Vec<_>>()
            .join(" | ");

        writer.write_record(&[
            &quote.aggregator,
            &quote.input_amount.to_string(),
            &quote.output_amount.to_string(),
            &quote.gas_estimate.to_string(),
            &quote.net_output.to_string(),
            &hop_path,
            &quote.route.len().to_string(),
        ])?;
    }

    writer.flush()?;
    Ok(())
}
