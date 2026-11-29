# Changelog

All notable changes to `vickrey` are documented in this file.

## [Unreleased]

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
- Phase 1 correctness hardening (brief §5, gates G1–G4): DSIC (zero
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
- Holmström (1979) / Laffont–Martimort limited-liability anti-shirking escrow designer (`design_escrow`, `optimize_escrow_schedule -> MoralHazardEscrow`) for noisy `chow`-style verifiers.
