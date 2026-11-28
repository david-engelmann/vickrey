"""Minimal quickstart for vickrey second-score auctions, VCG procurement, and escrows."""

from __future__ import annotations

import vickrey


def main() -> None:
    auction = vickrey.ScoreAuction(
        quality_weight=100.0, latency_weight=2.5, min_quality=0.70, max_latency=10.0
    )
    bids = [
        vickrey.AttributeBid("frontier_fast", quality=0.96, latency=1.8, ask_price=14.0),
        vickrey.AttributeBid("mid_model", quality=0.86, latency=2.4, ask_price=9.0),
        vickrey.AttributeBid("cheap_slow", quality=0.74, latency=6.0, ask_price=3.0),
    ]
    res = auction.clear(bids)
    print(f"Winner: {res.winner_id} | Clearing payment: {res.clearing_payment:.2f}")

    escrow = vickrey.optimize_escrow_schedule(
        honest_cost=12.0,
        shirk_cost=2.5,
        max_slash_bond=15.0,
        audit_cost=4.0,
        fp_rate=0.02,
        fn_rate=0.06,
    )
    print(
        f"Escrow: q*={escrow.audit_probability:.3f}, base={escrow.base_payment:.2f}, "
        f"slash={escrow.audit_fail_slash:.2f}"
    )


if __name__ == "__main__":
    main()
