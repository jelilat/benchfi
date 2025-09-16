use crate::models::Quote;

pub fn pick_best(quotes: &[Quote]) -> Option<&Quote> {
    quotes
        .iter()
        .max_by(|a, b| a.net_output.partial_cmp(&b.net_output).unwrap())
}
