# vickrey API reference

All items live in [`crates/vickrey/src/lib.rs`](../crates/vickrey/src/lib.rs). Every fallible call returns `Result<_, VickreyError>`, and the Python bindings raise `ValueError` with the same message. Python names and argument order match the Rust ones, and the defaults below are the Python keyword defaults from [`__init__.pyi`](../crates/vickrey-py/python/vickrey/__init__.pyi).

## Score auction

### `AttributeBid::new(bidder_id, quality, latency, ask_price)`

One sealed bid. `quality` must be in `[0, 1]`, `latency` and `ask_price` must be finite and `>= 0`, and `bidder_id` must be non-empty.

### `ScoreAuction::new(quality_weight, quality_exponent, latency_weight, latency_exponent, reserve_score, min_quality, max_latency)`

The buyer's value for a bid is

```text
V(q, d) = quality_weight * q^quality_exponent - latency_weight * d^latency_exponent
```

and the bid's score is `V(q, d) - ask_price`. Exponents must be in `(0, 4]`, `quality_weight > 0`, `latency_weight >= 0`, `min_quality` in `[0, 1]`, and `max_latency` either absent or `> 0`.

Python defaults are `quality_weight=100.0`, `quality_exponent=1.0`, `latency_weight=1.0`, `latency_exponent=1.0`, `reserve_score=0.0`, `min_quality=0.0`, `max_latency=None`.

### `ScoreAuction::clear(&bids)`

A bid is eligible when it meets `min_quality`, meets `max_latency` if set, and scores at least `reserve_score`. The highest eligible score wins. The payment is

```text
clearing_payment = V(winner) - max(reserve_score, best other eligible score)
```

so the winner's ask never sets its own price. Duplicate bidder ids are an error. `ScoreAuctionResult` fields are `winner_id` (`None` when no bid is eligible), `delivered_quality`, `delivered_latency`, `winning_ask`, `clearing_payment`, `information_rent`, `principal_net_surplus`, `benchmark_score` and `ranked_candidates` (each a `ScoredCandidate` with `bidder_id`, `gross_valuation`, `score` and `eligible`).

Other methods are `evaluate_valuation(quality, latency)`, `to_bytes` and `from_bytes`. Python also has `clear_batch` and pickling.

## Reserve score

### `empirical_score_atoms(samples)`

Turns a score sample into sorted distinct scores paired with their relative frequencies.

### `optimal_reserve_score(score_atoms, num_bidders, outside_option)`

For `num_bidders` independent scores drawn from `score_atoms`, returns the reserve score with the highest expected buyer surplus when a failed auction is worth `outside_option`. The candidates are every atom plus the outside option, and the expected surplus of each is computed exactly from the distribution. `ReserveScoreResult` fields are `reserve_score`, `expected_principal_surplus`, `sale_probability`, `virtual_value_at_reserve` and `num_bidders`. Python default is `outside_option=0.0`.

The result is only as good as the distribution you pass in. The README benchmark section shows a case where pooled scores suggest a high reserve while per-episode simulation finds the reserve does not bind.

## VCG procurement

### `PackageBid::new(bidder_id, package_id, tasks, ask_cost)`

One bundle bid. Each bidder can win at most one of its packages (XOR bidding). `package_id` must be non-empty and unique.

### `procure_vcg(tasks, bids, reserve_cost_per_task)`

Finds the cheapest way to cover `tasks` (1 to 16 unique, non-empty names) with at most one package per bidder, where any task left uncovered costs `reserve_cost_per_task` (finite and `> 0`, Python default `100.0`). Each winner is paid its Clarke pivot amount. The per-task fallback cost also caps what a sole bidder can be paid. `VcgProcurementResult` fields are `winning_package_ids`, `winning_bidders`, `vcg_payments`, `fallback_tasks`, `total_winning_asks`, `total_vcg_spend`, `total_social_cost` and `overpayment_ratio`.

## Escrow

### `design_escrow(honest_cost, shirk_cost, max_slash_bond, audit_probability, fp_rate, fn_rate)`

Returns the cheapest contract that keeps honest delivery at least as good for the contractor as shirking, never asks the contractor to post more than `max_slash_bond`, and leaves an honest contractor no worse off than declining. Requires `0 <= shirk_cost < honest_cost`, `audit_probability` in `(0, 1]`, both error rates in `[0, 1)` and `1 - fp_rate - fn_rate > 0`. Python defaults are `fp_rate=0.0`, `fn_rate=0.0`.

### `optimize_escrow_schedule(honest_cost, shirk_cost, max_slash_bond, audit_cost, fp_rate, fn_rate)`

Chooses the audit probability as well, minimizing expected payment to an honest contractor plus `audit_probability * audit_cost`. `audit_cost` must be finite and `> 0`.

Both return a `MoralHazardEscrow` with `base_payment`, `audit_pass_bonus`, `audit_fail_slash`, `audit_probability`, `expected_honest_payment`, `limited_liability_rent`, `incentive_margin` and `total_governance_cost`.

## Errors

`VickreyError` has one variant per invalid input, each with a message naming the bad value. See the `#[error(...)]` attributes at the top of [`lib.rs`](../crates/vickrey/src/lib.rs) for the full list.
