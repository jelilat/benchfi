use axum::{Router, routing::get};
use prometheus::{Encoder, GaugeVec, Registry, TextEncoder};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;

/// BenchFi metrics container
pub struct Metrics {
    pub outputs: GaugeVec,
}

impl Metrics {
    /// Create new metrics and register them
    pub fn new(registry: &Registry) -> Arc<Self> {
        let outputs = GaugeVec::new(
            prometheus::Opts::new(
                "BenchFi_quote_output",
                "Quote output amount from aggregator",
            ),
            &["aggregator", "pair", "size"], // labels
        )
        .unwrap();

        registry.register(Box::new(outputs.clone())).unwrap();

        Arc::new(Self { outputs })
    }
}

/// Run a metrics HTTP server (default port 9090)
pub async fn serve_metrics(registry: Registry) {
    let registry = Arc::new(Mutex::new(registry));

    let app = Router::new().route(
        "/metrics",
        get({
            let registry = registry.clone();
            move || {
                let registry = registry.clone();
                async move {
                    let encoder = TextEncoder::new();
                    let metric_families = registry.lock().await.gather();
                    let mut buffer = Vec::new();
                    encoder.encode(&metric_families, &mut buffer).unwrap();
                    String::from_utf8(buffer).unwrap()
                }
            }
        }),
    );

    let addr: SocketAddr = "0.0.0.0:9090".parse().unwrap();
    println!("Prometheus metrics server running at http://{addr}/metrics");

    axum::serve(
        tokio::net::TcpListener::bind(addr).await.unwrap(),
        app.into_make_service(),
    )
    .await
    .unwrap();
}
