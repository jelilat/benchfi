# BenchFi

**BenchFi** is a developer tool for benchmarking DEX aggregators. 

## ✨ Features
- Query multiple DEX aggregators.
- Benchmark outputs across tokens and trade sizes
- Export results as **JSON** or **CSV**
- Expose Prometheus metrics for **Grafana dashboards**
- CLI interface for one-shot benchmarks or continuous monitoring

### 📦 Supported Aggregators

- 1inch
- Odos
- Matcha (0x)

## 🚀 Usage

### Install
```bash
cargo install --path .
```

## Benchmark mode

Run a one-off benchmark:

```bash
benchfi bench --sell [TOKEN_IN] --buy [TOKEN_OUT] --sizes [SIZE] --chain [CHAIN]
```

Optional arguments:
- `--export-json [PATH]`
- `--export-csv [PATH]`
- `--detail` 

Example:

```bash
benchfi bench --sell 0xeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee --buy 0x6b175474e89094c44da98b954edeac495271d0f --sizes 1e18,1e19,1e20 --chain 1
```

Outputs a comparison table across supported aggregators.

## Server mode

Expose metrics on :9090 for Prometheus/Grafana:

```bash
benchfi serve --interval-secs 30
```

Metrics will appear at:

```
http://localhost:9090/metrics
```

## 📊 Grafana Dashboard

BenchFi integrates with Prometheus. Developers can create dashboards to visualise:

- Best aggregator per pair

- Route efficiency across trade sizes

- Historical performance trends

## 🔧 Roadmap

- Add more aggregators

- Track hops, latency, and net output after gas

- Replay benchmarks against past states

- Provide SDK for programmatic use

## 🧑‍💻 Why?

Aggregator teams (0x, 1inch, Odos) and wallet providers need to compare routing algorithms. BenchFi makes this easy — instead of guessing, devs can measure.