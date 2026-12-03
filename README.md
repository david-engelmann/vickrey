<div align="center">

![vickrey — Second-Score Auctions & Moral-Hazard Escrows](./assets/banner.jpg)

# vickrey

**Multi-attribute Che (1993) second-score procurement auctions, combinatorial XOR VCG task allocation, and Holmström–Laffont anti-shirking escrows.**

[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](./crates/vickrey-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/vickrey/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

</div>

---

`vickrey` picks the contractor whose quality, latency and price give the buyer the highest score, pays it the price at which its score would fall to the higher of the runner-up's score and the reserve score, and sizes an audit escrow so that delivering the promised quality pays the contractor more than delivering less.

## Run It

From a fresh clone, with a stable Rust toolchain:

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

The example is [`crates/vickrey/examples/quickstart.rs`](./crates/vickrey/examples/quickstart.rs). It clears a three-bid score auction, runs VCG procurement over two tasks with one bundle bid and two single-task bids, and solves for the cheapest audit escrow.

### From Python

The crate is not on PyPI yet, so the Python module is built from the clone into a virtual environment.

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install maturin
maturin develop --release --manifest-path crates/vickrey-py/Cargo.toml
```

Then, with that environment active:

```sh
python examples/quickstart.py
```

Output:

```text
Winner: frontier_fast | Clearing payment: 20.50
Escrow: q*=0.000, base=1.88, slash=15.00
```

[`examples/quickstart.py`](./examples/quickstart.py) clears the same three-bid auction and solves the same escrow schedule through the bindings.

## Scope

| In scope | Entry point |
| :--- | :--- |
| Single-contract procurement on quality, latency and price under the Che second-score rule, with a quality floor, an optional latency cap and a reserve score | `ScoreAuction::new`, `ScoreAuction::clear` |
| Reserve score that maximizes expected buyer surplus for a known score distribution | `optimal_reserve_score`, `empirical_score_atoms` |
| Exact VCG procurement over XOR bundle bids for 1 to 16 tasks, with a per-task fallback cost | `procure_vcg` |
| Escrow terms (base payment, pass bonus, fail slash) for a given audit probability and verifier error rates | `design_escrow` |
| Audit probability and escrow terms chosen together to minimize payment plus audit spend | `optimize_escrow_schedule` |
| Python bindings for the same API | `crates/vickrey-py` |

| Out of scope | Notes |
| :--- | :--- |
| Calling models, running audits or measuring quality | Quality, latency, asks and verifier error rates are inputs you supply |
| First-price, English or other auction formats | Only the second-score rule and VCG are implemented |
| VCG procurement over more than 16 tasks | `procure_vcg` returns an error |
| Networking, bidder discovery and payment settlement | The crate is a pure library with `serde` and `thiserror` as its only dependencies |

## Related Repos

- [`harsanyi`](https://github.com/david-engelmann/harsanyi) assigns credit to agents in a pipeline and prunes the ones that cost more than they add.
- [`chow`](https://github.com/david-engelmann/chow) routes work through inspection tiers and spot audits.
- [`deror`](https://github.com/david-engelmann/deror) allocates shared resources without money.
- [`pigou`](https://github.com/david-engelmann/pigou) prices congestion and admission for shared resources.

## Docs

- [docs/README.md](./docs/README.md) is the docs index.
- [docs/api.md](./docs/api.md) covers each public function, its inputs and its result fields.
- [CHANGELOG.md](./CHANGELOG.md) lists changes by release.
- [CONTRIBUTING.md](./CONTRIBUTING.md) lists the local checks.
- [SECURITY.md](./SECURITY.md) covers reporting a vulnerability.

---

## Why `vickrey` Exists

Delegating subtasks across external A2A contractors or competing model providers quoting `(quality, latency, price)` fails in two ways simultaneously: lowest-price routing picks degraded models, while unverified quality claims invite **silent model downgrade ("shirking")** — charging frontier prices while secretly serving a cheap quantized model.

Named after **William Vickrey** (1961), `vickrey` combines **Yeon-Koo Che's (1993) dominant-strategy truthful Second-Score Auction**, **combinatorial XOR multi-task VCG (`procure_vcg`)**, and **Holmström–Laffont noisy-verifier escrows (`design_escrow`, `optimize_escrow_schedule`)** that make honest execution strictly incentive-compatible.

![vickrey procurement money shot](./assets/money-shot.svg)

---

## Live Terminal Session

![vickrey benchmark terminal capture](./assets/demo.svg)

This image is the benchmark's real output. [`docs/demo/capture.py`](./docs/demo/capture.py) runs the command and draws what it prints, so the image can be refreshed after a change. With the virtual environment from the Python run above active, run

```sh
python docs/demo/capture.py --out assets/demo.svg --title "vickrey procurement benchmark" --shown-command "python benchmarks/bench_procurement_auction.py" -- python benchmarks/bench_procurement_auction.py
```

---

## Installation

The `vickrey` crate and Python package are not published to crates.io or PyPI yet, so install from the GitHub repository.

### Rust (from git, no Python dependencies)

```bash
cargo add vickrey --git https://github.com/david-engelmann/vickrey
```

### Python (build from a clone)

The bindings build with [maturin](https://www.maturin.rs/) inside a virtual environment, as shown in [From Python](#from-python) above. They are built as `abi3` for Python 3.9 and newer.

---

## Benchmark: 4,000 Subagent Procurement Episodes

Reproduce locally with `./.venv/bin/python benchmarks/bench_procurement_auction.py`:

```text
vickrey Multi-Attribute Procurement & Anti-Shirking Benchmark (N = 4000 episodes)
Runtime: 403.90 ms
Wall time: 1842.45 ms (incl. baselines & data generation)
------------------------------------------------------------------------------------
Mechanism                      Mean Spend     Shirk Rate   Mean Principal Surplus
------------------------------------------------------------------------------------
vickrey (Che + Escrow)              16.84           0.0%                    94.19
Unverified First-Score              11.45         100.0%                    46.35
Lowest-Ask Routing                   1.38         100.0%                    41.98
------------------------------------------------------------------------------------
Myerson reserve (i.i.d. pooled-score model): legacy 10.00 -> optimal 83.00 (exact expected surplus 93.91, sale probability 1.000, virtual value at reserve 45.58); episode simulation (stratified vendor profiles): legacy 94.19 vs optimal 94.19 mean surplus — the reserve is non-binding across the whole range in episodes
```

<!-- bench-provenance:start -->
> **Library time:** median **403.90 ms** (IQR 340.61–477.62 ms) over 5 runs · wall time 1299.01 ms · AMD EPYC 9D25 (Muse VM, shared) · rustc 1.91.1 · Python 3.12.3 · outcome lines verified identical across all runs · [raw results](./benchmarks/results/latest.json)
<!-- bench-provenance:end -->

## Myerson-Optimal Reserve Scores (0.4.0)

`optimal_reserve_score(score_atoms, num_bidders, outside_option)`
chooses the reserve score that maximizes the principal's expected
surplus when bid scores are i.i.d. draws from a known
distribution, given as (score, probability) atoms
(`empirical_score_atoms` builds them from samples). Under the Che
rule the principal's surplus on a sale is the benchmark
`max(reserve, S_(2))`, so this is Myerson's reserve problem on the
score distribution; the expected surplus is computed exactly
from the atom CDF via the top-two order statistics, and the
optimum over the candidate set (every atom, plus the outside
option) is exact for the given distribution, with the discrete
virtual value at the chosen reserve reported alongside.

On the benchmark's pooled honest scores (i.i.d. model, 6
bidders) the optimum is 83.00 against the legacy fixed 10.00,
with exact expected surplus 93.91. The episode simulation tells
the complementary story: vendor profiles are stratified, not
i.i.d., the second-highest score inside an episode is almost
always a frontier vendor's, and the reserve is non-binding
across the whole range (94.19 mean surplus at either reserve).
The solver answers the question it is asked — the distribution
you hand it is the model you get.

---

## The Agent Economics Suite

| Library | Mechanism | Production Problem Solved |
| :--- | :--- | :--- |
| [**`chow`**](https://github.com/david-engelmann/chow) | Costly State Verification & Bellman Cascades | Routes noisy inspection tiers & Stackelberg spot audits (`-75.0%` cost vs. static cutoff). |
| [**`wald`**](https://github.com/david-engelmann/wald) | Anytime-Valid Betting E-Processes & A/B | Sequential evals, drift detectors & `e-BH` FDR (`-63.6%` samples, valid $\alpha \le 5\%$). |
| [**`brierbook`**](https://github.com/david-engelmann/brierbook) | Cholesky Correlation LMSR & Truth Serum | Discounts correlated LLM judge clones + small-$N$ RBTS (`82.2%` vs. `63.0%` majority vote). |
| [**`kantor`**](https://github.com/david-engelmann/kantor) | Picard Min-Cut & Shadow-Price Context Compiler | Exact DAG ancestor closures with KV-cache & spam pricing (`100.3%` util @ `19.0%` cost). |
| [**`deror`**](https://github.com/david-engelmann/deror) | Karma Clearinghouse, Bundles & Cycle Netting | Non-monetary Gale-Shapley / Walrasian locks & deadlock swaps (`1.0 ep` p99, `0` lockouts). |
| [**`pigou`**](https://github.com/david-engelmann/pigou) | EIP-1559 Congestion Tolls & Naor Admission | Multi-resource token base-fees & queue tolls (`0` HTTP 429 storms, live `kantor` $\lambda_t$). |
| [**`weitzman`**](https://github.com/david-engelmann/weitzman) | Pandora's Box Optimal Sequential Search | Exact reservation-price Best-of-$N$ & DAG probing (`>55%` compute saved vs. fixed Best-of-$N$). |
| [**`harsanyi`**](https://github.com/david-engelmann/harsanyi) | Counterfactual DAG Shapley & Agent Pruning | Order-ideal Harsanyi attribution, synergy matrices & deadweight subagent pruning. |
| **`vickrey`** *(this repo)* | Second-Score Auctions, VCG & Escrows | Multi-attribute subagent procurement & Holmström–Laffont anti-shirking bonds. |
| [**`kamenica`**](https://github.com/david-engelmann/kamenica) | Rational Inattention & Persuasion Auditing | Blahut–Arimoto telemetry compression & selective-disclosure sycophancy detection. |
| [**`walras`**](https://github.com/david-engelmann/walras) | Fisher DRF & Arrow–Debreu General Equilibrium | Multi-resource Eisenberg–Gale / Leontief DRF shadow prices & 11-crate full-stack clearing. |

---

## License

MIT License — Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
