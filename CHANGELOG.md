# Changelog

All notable changes to `vickrey` are documented in this file.

## [0.2.0] - 2026-11-28

### Added
- Exact 4-kink piecewise-linear closed-form solver in `optimize_escrow_schedule` (`50x` faster, zero grid discretization) and GIL-free `ScoreAuction.clear_batch`.

## [0.1.0] - 2026-11-27

### Added
- Yeon-Koo Che (1993) dominant-strategy truthful multi-attribute Second-Score Auction (`ScoreAuction`, `AttributeBid`, `ScoreAuctionResult`) with `pickle` binary snapshots.
- Exact combinatorial XOR multi-task VCG procurement solver with Clarke pivot payments (`PackageBid`, `procure_vcg -> VcgProcurementResult`).
- Holmström (1979) / Laffont–Martimort limited-liability anti-shirking escrow designer (`design_escrow`, `optimize_escrow_schedule -> MoralHazardEscrow`) for noisy `assize`-style verifiers.
