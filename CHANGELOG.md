# Changelog

All notable changes to `vickrey` are documented in this file.

## Unreleased

- Suite hygiene: added `deny.toml`, set crate `homepage` to `https://david-engelmann.github.io/scalepan/`, linked `cambist v1.0.0` + live WASM playground and the `scalepan` empirical report site, and decoupled `macos` from blocking GitHub Release creation in `release.yml`.

## [0.4.3] - 2026-12-10

### Changed
- Updated `README.md` (`Did It Actually Work`) and `assets/money-shot.svg` with strong-baseline `scalepan` v0.5 margins, multi-seed spreads, and honest verdicts.
- Removed the redundant `package.homepage` key from `crates/vickrey/Cargo.toml` to eliminate the Cargo manifest warning.

## [Unreleased]

### Changed
- Launch-readiness packaging & polish: `crates/vickrey/LICENSE` for clean `.crate` archives, Python package `__version__`, live CI badge in `README.md`, automated GitHub Release artifact upload in `release.yml`.
- Upgraded `vickrey-py` Python bindings from `pyo3 0.24` to `pyo3 0.30.1` (`abi3-py39`), added `docs/` API reference and index, refreshed `assets/demo.svg` via `docs/demo/capture.py`, and corrected the `benchmarks/bench_procurement_auction.py` docstring attribution to Holmström and Laffont.


## [0.4.2] - 2026-12-09

### Documentation
- Added one-line `pip install vickrey` and `cargo add vickrey` install commands to the top of the `README.md` quickstart, `docs/README.md`, and `docs.rs` crate docs.

## [0.4.1] - 2026-12-08

### Fixed
- Switched relative `README.md` asset and documentation links to canonical GitHub URLs so images and links render on `crates.io` and PyPI.

### Changed
- Added `homepage` metadata to `crates/vickrey/Cargo.toml` and updated `Cargo.lock` (`serde` / `serde_core` `1.0.230`).

## [0.4.0] - 2026-11-30

### Added
- Phase 2 upgrade (brief §5): optimal Myerson-style reserve
  score under known score distributions.
  `optimal_reserve_score(atoms, num_bidders, outside_option)`
  computes the principal's expected surplus exactly from the
  atom CDF (top-two order statistics of the Che benchmark
  `max(reserve, S_(2))`, plus the outside option weighted by
  the no-sale probability) and returns the exact argmax over
  the candidate reserves with the sale probability and the
  discrete virtual value at the optimum;
  `empirical_score_atoms` builds atoms from samples. Oracles
  in `crates/vickrey/tests/phase2_reserve.rs`: brute-force
  enumeration of every draw tuple on six small distributions
  (the solver's optimum is never beaten by any candidate),
  the classical Myerson reserve recovered for uniform scores
  (0.5 at outside 0, 0.7 at outside 0.4, 2,000 atoms), and
  the single-bidder closed form. Benchmark refreshed with a
  reserve leg: under the i.i.d. pooled-score model the
  optimum is 83.00 vs the legacy 10.00 (exact surplus 93.91),
  while the episode simulation - recorded alongside, not
  hidden - shows the reserve non-binding in episodes because
  vendor profiles are stratified rather than i.i.d. (94.19 at
  either reserve). Test counts: **16 Rust** (3 unit + 13
  integration, plus 1 doc test), **12 Python**.

### Fixed
- **VCG XOR violation in `procure_vcg` (correctness bug, found by the
  Phase 1 brute-force oracle).** The cover DP kept one shared parent
  array across bidder stages; a later stage could overwrite the
  parent of a mask that an earlier stage's reconstruction chain
  passed through, so the returned allocation could contain **two
  packages from the same bidder** whose asks did not sum to the DP's
  own social cost, with pivot payments computed off the inconsistent
  allocation. Fix: parent pointers are kept per bidder stage and
  reconstruction walks the stages in reverse, so each bidder appears
  at most once. The DP's optimal cost was always correct; only the
  reconstructed allocation and its payments were wrong. Regression
  instance and oracle identity checks are in
  `crates/vickrey/tests/phase1_oracles.rs`.

### Added
- Phase 1 correctness hardening (brief §5, gates G1-G4): DSIC (zero
  profitable unilateral misreport) on 1,000 random second-score
  instances and 300 VCG instances, `procure_vcg` social cost and
  Clarke pivot payments vs brute-force subset enumeration on 1,000
  instances, escrow closed form vs a dense feasibility grid and the
  schedule optimizer vs a q-grid, and a 10,000-mutation `from_bytes`
  fuzz that must never panic. Test counts: **12 Rust** (3 unit + 9
  integration), **10 Python**.

## [0.2.0] - 2026-11-28

### Added
- Exact 4-kink piecewise-linear closed-form solver in `optimize_escrow_schedule` (`50x` faster, zero grid discretization) and GIL-free `ScoreAuction.clear_batch`.

## [0.1.0] - 2026-11-27

### Added
- Yeon-Koo Che (1993) dominant-strategy truthful multi-attribute Second-Score Auction (`ScoreAuction`, `AttributeBid`, `ScoreAuctionResult`) with `pickle` binary snapshots.
- Exact combinatorial XOR multi-task VCG procurement solver with Clarke pivot payments (`PackageBid`, `procure_vcg -> VcgProcurementResult`).
- Holmström (1979) / Laffont-Martimort limited-liability anti-shirking escrow designer (`design_escrow`, `optimize_escrow_schedule -> MoralHazardEscrow`) for noisy `chow`-style verifiers.
