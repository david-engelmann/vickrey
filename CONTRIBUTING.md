# Contributing to `vickrey`

Contributions are welcome! `vickrey` maintains strict determinism, zero `unsafe` code, and zero runtime network/async dependencies in the core Rust crate.

## Local Verification Gates

Run all checks before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo check -p vickrey --target wasm32-unknown-unknown
cargo test --workspace
./.venv/bin/maturin develop --release --manifest-path crates/vickrey-py/Cargo.toml
./.venv/bin/python -m mypy.stubtest vickrey
./.venv/bin/mypy --strict tests/ examples/ benchmarks/
./.venv/bin/pytest tests/
./.venv/bin/python benchmarks/bench_procurement_auction.py
```

## Engineering Rules

1. `#![forbid(unsafe_code)]` must remain enabled in `crates/vickrey`.
2. `crates/vickrey` must carry zero Python/`pyo3` dependencies (`serde` and `thiserror` only) and compile cleanly on `wasm32-unknown-unknown`.
3. Any stochastic operation must accept an explicit `u64` seed via pure-Rust `SplitMix64` — never read OS entropy or wall-clock time in core logic.
4. All invalid inputs (`NaN`, `Inf`, out-of-range probabilities, non-positive costs/capacities) must return typed `thiserror` variants mapped to Python `ValueError`.
