# vickrey examples

Each script runs as is with the virtual environment from the [README's Python install](../README.md#python-build-from-a-clone) active, for example `python examples/quickstart.py`. The README shows each script's real output.

| Script | What it shows |
| :--- | :--- |
| [quickstart.py](./quickstart.py) | A three-bid second-score auction and an escrow schedule from `optimize_escrow_schedule` |
| [reserve_score.py](./reserve_score.py) | `optimal_reserve_score` for 1, 2 and 6 bidders, `empirical_score_atoms`, and a one-bidder auction with and without the reserve |

The Rust example is [crates/vickrey/examples/quickstart.rs](../crates/vickrey/examples/quickstart.rs), run with `cargo run -q -p vickrey --example quickstart`. [docs/how-it-works.md](../docs/how-it-works.md) works the quickstart auction by hand.
