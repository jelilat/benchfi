use crate::models::{Quote, RouteHop};
use comfy_table::{Cell, Color, Table, presets::UTF8_FULL};

pub fn print_results(results: &[Quote], detail: bool) {
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);

    if detail {
        table.set_header(vec![
            "Aggregator",
            "Input",
            "Output",
            "Gas",
            "Net",
            "Hop From",
            "Hop To",
            "Source",
            "In→Out",
        ]);

        for r in results {
            for hop in &r.route {
                table.add_row(vec![
                    r.aggregator.clone(),
                    format!("{}", r.input_amount),
                    format!("{}", r.output_amount),
                    format!("{}", r.gas_estimate),
                    format!("{}", r.net_output),
                    hop.from_token.clone(),
                    hop.to_token.clone(),
                    hop.source.clone(),
                    format!("{:.4} → {:.4}", hop.input_amount, hop.output_amount),
                ]);
            }
        }
    } else {
        table.set_header(vec![
            "Aggregator",
            "Input",
            "Output",
            "Gas",
            "Net",
            "Hops",
            "Hop Count",
        ]);

        let max_output = results
            .iter()
            .map(|r| r.output_amount)
            .fold(f64::MIN, f64::max);

        for r in results {
            let color = if (r.output_amount - max_output).abs() < f64::EPSILON {
                Color::Green
            } else {
                Color::Red
            };

            let hop_path: String = r
                .route
                .iter()
                .map(|h| format!("{}→{}", h.from_token, h.to_token))
                .collect::<Vec<_>>()
                .join(" | ");

            table.add_row(vec![
                Cell::new(r.aggregator.clone()),
                Cell::new(format!("{}", r.input_amount)),
                Cell::new(format!("{}", r.output_amount)).fg(color),
                Cell::new(format!("{}", r.gas_estimate)),
                Cell::new(format!("{}", r.net_output)),
                Cell::new(hop_path),
                Cell::new(format!("{}", r.route.len())),
            ]);
        }
    }

    println!("{table}");
}
