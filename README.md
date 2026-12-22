<div align="center">

![vickrey, agent bidding and delivery verification](https://raw.githubusercontent.com/david-engelmann/vickrey/main/assets/banner.jpg)

# vickrey

**Pick the best agent bid and verify delivery using truthful VCG auctions and refundable deposits**

[![CI](https://github.com/david-engelmann/vickrey/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/vickrey/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/vickrey?style=flat-square&color=F59E0B)](https://crates.io/crates/vickrey)
[![docs.rs](https://img.shields.io/docsrs/vickrey?style=flat-square)](https://docs.rs/vickrey)
[![PyPI](https://img.shields.io/pypi/v/vickrey?style=flat-square&color=3776AB)](https://pypi.org/project/vickrey/)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](https://github.com/david-engelmann/vickrey/blob/main/crates/vickrey-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](https://github.com/david-engelmann/vickrey/blob/main/crates/vickrey/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](https://github.com/david-engelmann/vickrey/blob/main/LICENSE)

[**The Problem**](#the-problem) · [**Did It Work?**](#did-it-actually-work) · [**Quickstart**](#30-second-quickstart) · [**Docs**](#install--docs)

</div>

---

## The Problem

If you simply route jobs to the cheapest bid, subagents cut corners on unseen quality (`100%` shirking in our test). If you pick the highest first-score bid and pay their asking price, vendors learn to inflate quotes above cost (`+1.36/job` overcharge in `scalepan` Q9).

`vickrey` combines **runner-up pricing** (the winner gets the runner-up's net offer value, so bidding honest costs is best) with **minimal refundable delivery deposits** (making high-effort delivery pay off while lazy delivery forfeits the deposit).

## Did It Actually Work?

**Verdict: Loss against honest non-shirking contractors (`94.20` vs `96.34`, `-2.15`, `-----`), and Win when contractors shirk or shade bids (`94.20` vs `46.34`, `+47.86`, `+++++`; `0.0000` lying regret across `3/3` cost grids in `R6`).**

![vickrey honest baseline trade-off vs anti-shirking regime](https://raw.githubusercontent.com/david-engelmann/vickrey/main/assets/money-shot.svg)

In the pre-registered [`scalepan` v0.5 audit](https://github.com/david-engelmann/scalepan/blob/main/docs/results.md) (5 fixed SplitMix64 seeds x 2,000 procurement episodes):

| Mechanism & Regime (5-seed mean) | Mean Buyer Surplus | Shirk Rate | Margin (`vickrey` - Baseline, 5 Seeds) | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **Honest-Agent First-Score (`0%` shirking)** *(strongest if trusted)* | **96.34** | 0.0% | **`-2.15`** (`-2.18` to `-2.09`, `-----`) | **Loss** |
| **`vickrey` (Che second-score + escrow)** | **94.20** | **0.0%** | reference | Depends on threat model |
| Strategic Unverified First-Score (`100%` shirking) | 46.34 | 100.0% | **`+47.86`** (`+47.83` to `+47.89`, `+++++`) | **Win** |

**Assumptions & when to use it:**
- **Escrow is an insurance tax against honest pools:** When workers/subagents are trusted or first-party (no model-downgrade shirking or strategic ask padding), running randomized audits and escrow bonds costs `-2.15` per episode for zero benefit (**Loss**).
- **When external vendors can shirk (`scalepan` Q9/R6 + v0.5):** When third-party vendors can deliver cheaper low-quality outputs unless penalized, `vickrey` forces `0%` shirking (`+47.86` surplus gain) and `0.0000` lying profit vs `+0.70` to `+1.37`/job under first-price.

## 30-Second Quickstart

```sh
pip install vickrey   # Python 3.9+ (prebuilt wheels)
cargo add vickrey   # Rust
```

**Rust:**

```sh
git clone https://github.com/david-engelmann/vickrey
cd vickrey
cargo run -q -p vickrey --example quickstart
```

Output:

```text
Winner: Some("frontier_fast") | Payment: 20.50 (ask 14.00)
VCG payments: {"bundle_specialist": 14.5}
Optimal escrow q*=0.000, total governance cost=12.00
```

**Python:**

```python
import vickrey

auction = vickrey.ScoreAuction(quality_weight=100.0, quality_exponent=1.0, latency_weight=2.0, latency_exponent=1.0, reserve_score=10.0)
res = auction.clear([
    vickrey.AttributeBid("frontier_fast", quality=0.95, latency=1.5, ask_price=14.0),
    vickrey.AttributeBid("budget_mid", quality=0.90, latency=2.0, ask_price=26.0),
])
print(res.winner_id, res.clearing_payment, res.principal_net_surplus)
```

<details>
<summary>Terminal session recording</summary>

![vickrey live terminal session](https://raw.githubusercontent.com/david-engelmann/vickrey/main/assets/demo.svg)

</details>

## Install & Docs

**Rust** (`crates/vickrey`):

```sh
cargo add vickrey
```

Or in `Cargo.toml`:

```toml
[dependencies]
vickrey = "0.4"
```

**Python 3.9+** (`crates/vickrey-py`):

```sh
pip install vickrey
```

Prebuilt wheels for Linux (`x86_64`, `aarch64`), macOS (`x86_64`, `aarch64`), and Windows (`x64`) are also attached to [GitHub Releases](https://github.com/david-engelmann/vickrey/releases/latest). Or build from source:

```sh
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/vickrey-py/Cargo.toml
```

**Documentation:**
- [How it works](https://github.com/david-engelmann/vickrey/blob/main/docs/how-it-works.md): Second-score pricing, package VCG pivots, and escrow math
- [API reference](https://github.com/david-engelmann/vickrey/blob/main/docs/api.md): ScoreAuction, PackageBid VCG, and EscrowContract APIs
- [Benchmark JSON](https://github.com/david-engelmann/vickrey/blob/main/benchmarks/results/latest.json): 4,000-episode procurement and reserve score metrics

## The Agent Economics Suite

| Library | What it does |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Decide when to trust, verify, or block agent actions using tiered verification thresholds and spot audits |
| [`wald`](https://github.com/david-engelmann/wald) | Early stopping for AI evals and drift monitors using anytime-valid sequential e-processes |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Aggregate AI judge scores using Brier scoring, correlation discounting, and Bayesian Truth Serum |
| [`kantor`](https://github.com/david-engelmann/kantor) | Pack high-value chunks into an LLM context budget using shadow pricing, dependency closure, and deduplication |
| [`deror`](https://github.com/david-engelmann/deror) | Schedule shared locks across AI agents using karma credits, stable matching, and deadlock cycle netting |
| [`pigou`](https://github.com/david-engelmann/pigou) | Prevent 429 retry storms across AI agent fleets using priority admission and dynamic congestion pricing |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Order model and tool calls and stop early using Weitzman's Pandora's Box reservation prices |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Attribute credit and prune deadweight steps in multi-agent DAGs using Shapley values |
| **`vickrey`** *(this repo)* | Pick the best agent bid and verify delivery using truthful VCG auctions and refundable deposits |
| [`kamenica`](https://github.com/david-engelmann/kamenica) | Compress agent telemetry and audit misleading summaries using rational inattention and Bayesian persuasion |
| [`walras`](https://github.com/david-engelmann/walras) | Allocate shared GPU, token, and review budgets across agent teams using Fisher market equilibrium |
| [`cambist`](https://github.com/david-engelmann/cambist) | Unified v1.0.0 umbrella crate (`cargo add cambist`, `pip install cambist`), 6-stage `ClearingFloor`, and [live WASM playground](https://david-engelmann.github.io/cambist/) |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Pre-registered benchmark suite and [static empirical report site](https://david-engelmann.github.io/scalepan/) comparing agent-economics libraries against strong simple baselines on shared random streams |

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](https://github.com/david-engelmann/vickrey/blob/main/LICENSE).
