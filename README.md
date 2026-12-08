<div align="center">

![vickrey, agent bidding and delivery verification](./assets/banner.jpg)

# vickrey

**Pick the best agent bid and verify delivery**

[![CI](https://github.com/david-engelmann/vickrey/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/vickrey/actions/workflows/ci.yml)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](./crates/vickrey-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/vickrey/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

[**The Problem**](#the-problem) · [**Did It Work?**](#did-it-actually-work) · [**Quickstart**](#30-second-quickstart) · [**Docs**](#install--docs)

</div>

---

## The Problem

If you simply route jobs to the cheapest bid, subagents cut corners on unseen quality (`100%` shirking in our test). If you pick the highest first-score bid and pay their asking price, vendors learn to inflate quotes above cost (`+1.36/job` overcharge in `scalepan` Q9).

`vickrey` combines **runner-up pricing** (the winner gets the runner-up's net offer value, so bidding honest costs is best) with **minimal refundable delivery deposits** (making high-effort delivery pay off while lazy delivery forfeits the deposit).

## Did It Actually Work?

**Yes: 0% contractor shirking (+94.2 vs +46.4 buyer surplus) and 0.0000 profit from inflating bids across all tested cost grids.**

![vickrey procurement value and truthful bidding](./assets/money-shot.svg)

| Mechanism (4,000 episodes / `scalepan` Q9) | Shirking Rate | Lying Profit (`scalepan`) | Buyer Net Surplus |
| :--- | :--- | :--- | :--- |
| **`vickrey` (Runner-up + Deposit)** | **0.0%** | **0.0000** *(1.0x bid best)* | **+94.19** |
| Unverified First-Score | 100.0% | +1.3580 *(1.5x markup pays)* | +46.35 |
| Lowest-Ask Routing | 100.0% | n/a | +41.98 |

**When it helps vs. when it does not:**
- **Confirmed across all 3 spreads (`scalepan` R6):** Under `vickrey` VCG, empirical regret from bidding truthfully is `0.0000`, whereas first-price rewards bid inflation (`+0.70` to `+1.37`/job).
- **Important nuance on reserves:** Choosing the Myerson reserve matters only when contractor offers fall near your walk-away floor. In stratified high-quality pools (`latest.json`), lifting the reserve from `10` to `83` was non-binding (`94.19` surplus either way).

## 30-Second Quickstart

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

![vickrey live terminal session](./assets/demo.svg)

</details>

## Install & Docs

**Rust** (`crates/vickrey`):

```toml
[dependencies]
vickrey = { git = "https://github.com/david-engelmann/vickrey" }
```

**Python 3.9+** (`crates/vickrey-py`):

```sh
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/vickrey-py/Cargo.toml
```

**Documentation:**
- [How it works](./docs/how-it-works.md): Second-score pricing, package VCG pivots, and escrow math
- [API reference](./docs/api.md): ScoreAuction, PackageBid VCG, and EscrowContract APIs
- [Benchmark JSON](./benchmarks/results/latest.json): 4,000-episode procurement and reserve score metrics

## The Agent Economics Suite

| Library | What it does |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Decide when to trust, verify, or block agent actions |
| [`wald`](https://github.com/david-engelmann/wald) | Early stopping for evals without false-alarm inflation |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Aggregate AI judge scores while discounting duplicate models |
| [`kantor`](https://github.com/david-engelmann/kantor) | Pack the highest-value chunks into an LLM context budget |
| [`deror`](https://github.com/david-engelmann/deror) | Fair lock and slot scheduling for multi-agent systems |
| [`pigou`](https://github.com/david-engelmann/pigou) | Priority admission and backpressure for AI agent fleets |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Pick which model or tool to try next |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Find which steps in an agent pipeline actually matter |
| **`vickrey`** *(this repo)* | Pick the best agent bid and verify delivery |
| [`kamenica`](https://github.com/david-engelmann/kamenica) | Compress agent telemetry and catch misleading summaries |
| [`walras`](https://github.com/david-engelmann/walras) | Share GPU, token, and review budgets across agent teams |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Honest benchmarks comparing agent-economics libraries against simple baselines |

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
