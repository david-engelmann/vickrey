<div align="center">

![vickrey — Second-Score Auctions & Moral-Hazard Escrows](./assets/banner.jpg)

# vickrey

**Multi-attribute Che (1993) second-score procurement auctions, combinatorial XOR VCG task allocation, and Holmström–Laffont anti-shirking escrows.**

[![Crates.io](https://img.shields.io/crates/v/vickrey.svg?style=flat-square&logo=rust)](https://crates.io/crates/vickrey)
[![PyPI](https://img.shields.io/pypi/v/vickrey.svg?style=flat-square&logo=python&logoColor=white)](https://pypi.org/project/vickrey/)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](https://pypi.org/project/vickrey/)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/vickrey/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

</div>

---

## Why `vickrey` Exists

Delegating subtasks across external A2A contractors or competing model providers quoting `(quality, latency, price)` fails in two ways simultaneously: lowest-price routing picks degraded models, while unverified quality claims invite **silent model downgrade ("shirking")** — charging frontier prices while secretly serving a cheap quantized model.

Named after **William Vickrey** (1961), `vickrey` combines **Yeon-Koo Che's (1993) dominant-strategy truthful Second-Score Auction**, **combinatorial XOR multi-task VCG (`procure_vcg`)**, and **Holmström–Laffont noisy-verifier escrows (`design_escrow`, `optimize_escrow_schedule`)** that make honest execution strictly incentive-compatible.

![vickrey procurement money shot](./assets/money-shot.svg)

---

## Live Terminal Session

![vickrey live terminal session](./assets/demo.svg)

---

## Benchmark: 4,000 Subagent Procurement Episodes

Reproduce locally with `./.venv/bin/python benchmarks/bench_procurement_auction.py`:

```text
vickrey Multi-Attribute Procurement & Anti-Shirking Benchmark (N = 4000 episodes)
------------------------------------------------------------------------------------
Mechanism                      Mean Spend     Shirk Rate   Mean Principal Surplus
------------------------------------------------------------------------------------
vickrey (Che + Escrow)              16.84           0.0%                    94.19
Unverified First-Score              11.45         100.0%                    46.35
Lowest-Ask Routing                   1.38         100.0%                    41.98
------------------------------------------------------------------------------------
```

<!-- bench-provenance:start -->
> **Library time:** median **117.10 ms** (IQR 85.19–130.34 ms) over 5 runs · wall time 339.60 ms · Apple M3 Max · rustc 1.99.1 (58cf8f9c3 2026-10-13) (Homebrew) · Python 3.12.7 · outcome lines verified identical across all runs · [raw results](./benchmarks/results/latest.json)
<!-- bench-provenance:end -->

---

## The Agent Economics Suite

| Library | Mechanism | Production Problem Solved |
| :--- | :--- | :--- |
| [**`assize`**](https://github.com/david-engelmann/assize) | Costly State Verification & Bellman Cascades | Routes noisy inspection tiers & Stackelberg spot audits (`-75.0%` cost vs. static cutoff). |
| [**`ville`**](https://github.com/david-engelmann/ville) | Anytime-Valid Betting E-Processes & A/B | Sequential evals, drift detectors & `e-BH` FDR (`-63.6%` samples, valid $\alpha \le 5\%$). |
| [**`brierbook`**](https://github.com/david-engelmann/brierbook) | Cholesky Correlation LMSR & Truth Serum | Discounts correlated LLM judge clones + small-$N$ RBTS (`82.2%` vs. `63.0%` majority vote). |
| [**`kantor`**](https://github.com/david-engelmann/kantor) | Picard Min-Cut & Shadow-Price Context Compiler | Exact DAG ancestor closures with KV-cache & spam pricing (`100.3%` util @ `19.0%` cost). |
| [**`deror`**](https://github.com/david-engelmann/deror) | Karma Clearinghouse, Bundles & Cycle Netting | Non-monetary Gale-Shapley / Walrasian locks & deadlock swaps (`1.0 ep` p99, `0` lockouts). |
| [**`pigou`**](https://github.com/david-engelmann/pigou) | EIP-1559 Congestion Tolls & Naor Admission | Multi-resource token base-fees & queue tolls (`0` HTTP 429 storms, live `kantor` $\lambda_t$). |
| [**`weitzman`**](https://github.com/david-engelmann/weitzman) | Pandora's Box Optimal Sequential Search | Exact reservation-price Best-of-$N$ & DAG probing (`>55%` compute saved vs. fixed Best-of-$N$). |
| [**`myerson`**](https://github.com/david-engelmann/myerson) | Counterfactual DAG Shapley & Agent Pruning | Order-ideal Harsanyi attribution, synergy matrices & deadweight subagent pruning. |
| **`vickrey`** *(this repo)* | Second-Score Auctions, VCG & Escrows | Multi-attribute subagent procurement & Holmström–Laffont anti-shirking bonds. |
| [**`kamenica`**](https://github.com/david-engelmann/kamenica) | Rational Inattention & Persuasion Auditing | Blahut–Arimoto telemetry compression & selective-disclosure sycophancy detection. |
| [**`walras`**](https://github.com/david-engelmann/walras) | Fisher DRF & Arrow–Debreu General Equilibrium | Multi-resource Eisenberg–Gale / Leontief DRF shadow prices & 11-crate full-stack clearing. |

---

## License

MIT License — Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
