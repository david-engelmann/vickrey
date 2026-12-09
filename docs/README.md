# vickrey docs

This folder documents the `vickrey` crate and its Python bindings. Every page names the function in [`crates/vickrey/src/lib.rs`](../crates/vickrey/src/lib.rs) that does the work, so you can read the code behind each statement.

## Install

```sh
pip install vickrey   # Python 3.9+ (prebuilt wheels)
cargo add vickrey   # Rust
```

| Page | What it covers |
| :--- | :--- |
| [api.md](./api.md) | Each public type and function, its inputs, its result fields and the errors it returns |
| [how-it-works.md](./how-it-works.md) | The quickstart auction worked by hand, checked against `ScoreAuction.clear` |
| [../examples/README.md](../examples/README.md) | Every runnable example and what it shows |
| [../README.md](../README.md) | Plain-English overview, benchmark chart, quickstart, and suite links |
| [../crates/vickrey/examples/quickstart.rs](../crates/vickrey/examples/quickstart.rs) | The Rust example shown in the README |
| [../examples/quickstart.py](../examples/quickstart.py) | The same flow through the Python bindings |
| [../examples/reserve_score.py](../examples/reserve_score.py) | `optimal_reserve_score` for 1, 2 and 6 bidders, `empirical_score_atoms`, and a one-bidder auction with and without the reserve |
| [../examples/package_procurement.py](../examples/package_procurement.py) | `procure_vcg` on bundle bids, with the VCG payments worked out in [../examples/README.md](../examples/README.md#package-procurement) |
| [../examples/escrow_with_noisy_audits.py](../examples/escrow_with_noisy_audits.py) | `design_escrow` terms as the audit's error rates grow |
| [../crates/vickrey/tests/phase2_reserve.rs](../crates/vickrey/tests/phase2_reserve.rs) | Tests for the reserve-score solver |
| [../benchmarks/bench_procurement_auction.py](../benchmarks/bench_procurement_auction.py) | The benchmark script, with recorded results in [../benchmarks/results/latest.json](../benchmarks/results/latest.json) |
| [demo/capture.py](./demo/capture.py) | Renders a real command's output to an SVG, used for [../assets/demo.svg](../assets/demo.svg) |
| [../CHANGELOG.md](../CHANGELOG.md) | Changes by release |
| [../CONTRIBUTING.md](../CONTRIBUTING.md) | Local checks to run before a pull request |

Running `cargo doc --no-deps -p vickrey --open` builds the API reference locally from the `///` comments in the source.

## The three parts

1. **Score auction.** A buyer states how much it values quality and latency. Each bid's score is that value minus its ask. The highest eligible score wins and is paid enough that its score drops to the higher of the next eligible score and the reserve score. See `ScoreAuction` in [api.md](./api.md#score-auction).
2. **VCG procurement.** When the buyer needs several tasks done and contractors bid on bundles, `procure_vcg` finds the cheapest cover and pays each winner its Clarke pivot amount. Tasks nobody covers fall back to a fixed per-task cost. See [api.md](./api.md#vcg-procurement).
3. **Escrow.** A contractor could save money by delivering lower quality. `design_escrow` and `optimize_escrow_schedule` set a base payment, a bonus on a passed audit and a slash on a failed one, so honest delivery pays the contractor at least as much as shirking even when the verifier makes mistakes. See [api.md](./api.md#escrow).
