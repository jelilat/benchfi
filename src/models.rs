use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Quote {
    pub aggregator: String,
    pub block: u64,
    pub input_token: String,
    pub output_token: String,
    pub input_amount: f64,
    pub output_amount: f64,
    pub gas_estimate: f64,
    pub net_output: f64,
    pub route: Vec<RouteHop>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RouteHop {
    pub from_token: String,
    pub to_token: String,
    pub source: String,
    pub input_amount: f64,
    pub output_amount: f64,
    pub proportion_bps: f64,
}

// 1inch API specific models
#[derive(Debug, Deserialize)]
pub struct TokenInfo {
    pub address: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    #[serde(rename = "logoURI")]
    pub logo_uri: Option<String>,
    #[serde(rename = "domainVersion")]
    pub domain_version: Option<String>,
    pub eip2612: Option<bool>,
    #[serde(rename = "isFoT")]
    pub is_fot: Option<bool>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct SelectedLiquiditySource {
    pub name: String,
    pub part: f64,
    pub gas: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct TokenHop {
    pub part: f64,
    pub dst: String,
    #[serde(rename = "fromTokenId")]
    pub from_token_id: u32,
    #[serde(rename = "toTokenId")]
    pub to_token_id: u32,
    pub protocols: Vec<SelectedLiquiditySource>,
}

#[derive(Debug, Deserialize)]
pub struct TokenSwaps {
    pub token: String,
    pub hops: Vec<TokenHop>,
}

#[derive(Debug, Deserialize)]
pub struct OneInchQuoteResponse {
    #[serde(rename = "srcToken")]
    pub src_token: TokenInfo,
    #[serde(rename = "dstToken")]
    pub dst_token: TokenInfo,
    #[serde(rename = "dstAmount")]
    pub dst_amount: String,
    pub protocols: Vec<TokenSwaps>,
}

#[derive(Debug, Deserialize)]
pub struct OneInchError {
    pub error: String,
    pub description: String,
    #[serde(rename = "statusCode")]
    pub status_code: u16,
    #[serde(rename = "requestId")]
    pub request_id: String,
    pub meta: Option<Vec<serde_json::Value>>,
}

// Odos API specific models
#[derive(Debug, serde::Serialize)]
pub struct OdosInputToken {
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    pub amount: String,
}

#[derive(Debug, serde::Serialize)]
pub struct OdosOutputToken {
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
    pub proportion: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct OdosQuoteRequest {
    #[serde(rename = "chainId")]
    pub chain_id: u64,
    #[serde(rename = "inputTokens")]
    pub input_tokens: Vec<OdosInputToken>,
    #[serde(rename = "outputTokens")]
    pub output_tokens: Vec<OdosOutputToken>,
    #[serde(rename = "userAddr", skip_serializing_if = "Option::is_none")]
    pub user_addr: Option<String>,
    #[serde(rename = "slippageLimitPercent")]
    pub slippage_limit_percent: f64,
    #[serde(rename = "referralCode")]
    pub referral_code: u32,
    #[serde(rename = "disableRFQs")]
    pub disable_rfqs: bool,
    pub compact: bool,
    #[serde(rename = "pathViz")]
    pub path_viz: bool,
    #[serde(rename = "pathVizImage")]
    pub path_viz_image: bool,
    #[serde(rename = "pathVizImageConfig", skip_serializing_if = "Option::is_none")]
    pub path_viz_image_config: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct OdosQuoteResponse {
    pub deprecated: Option<String>,
    #[serde(rename = "traceId")]
    pub trace_id: Option<String>,
    #[serde(rename = "inTokens")]
    pub in_tokens: Vec<String>,
    #[serde(rename = "outTokens")]
    pub out_tokens: Vec<String>,
    #[serde(rename = "inAmounts")]
    pub in_amounts: Vec<String>,
    #[serde(rename = "outAmounts")]
    pub out_amounts: Vec<String>,
    #[serde(rename = "gasEstimate")]
    pub gas_estimate: u64,
    #[serde(rename = "dataGasEstimate")]
    pub data_gas_estimate: Option<u64>,
    #[serde(rename = "gweiPerGas")]
    pub gwei_per_gas: f64,
    #[serde(rename = "gasEstimateValue")]
    pub gas_estimate_value: f64,
    #[serde(rename = "inValues")]
    pub in_values: Vec<f64>,
    #[serde(rename = "outValues")]
    pub out_values: Vec<f64>,
    #[serde(rename = "netOutValue")]
    pub net_out_value: f64,
    #[serde(rename = "priceImpact")]
    pub price_impact: f64,
    #[serde(rename = "percentDiff")]
    pub percent_diff: f64,
    #[serde(rename = "partnerFeePercent")]
    pub partner_fee_percent: Option<f64>,
    #[serde(rename = "pathId")]
    pub path_id: String,
    #[serde(rename = "pathVizImage")]
    pub path_viz_image: Option<String>,
    #[serde(rename = "blockNumber")]
    pub block_number: u64,
}

#[derive(Debug, Deserialize)]
pub struct OdosValidationError {
    pub detail: Vec<OdosValidationDetail>,
}

#[derive(Debug, Deserialize)]
pub struct OdosValidationDetail {
    pub loc: Vec<serde_json::Value>,
    pub msg: String,
    #[serde(rename = "type")]
    pub error_type: String,
}

// Common trait for all aggregator integrations
#[async_trait::async_trait]
pub trait Aggregator {
    fn name(&self) -> &'static str;
    async fn get_quote(
        &self,
        token_in: &str,
        token_out: &str,
        amount: f64,
        chain_id: u64,
        wallet_address: Option<&str>,
    ) -> anyhow::Result<Quote>;
}
