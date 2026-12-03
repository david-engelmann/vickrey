"""Choose a reserve score with `optimal_reserve_score`, then auction with it.

Bid scores are modelled as i.i.d. draws from a known distribution, given
as (score, probability) atoms. `optimal_reserve_score` returns the reserve
that maximizes the principal's expected surplus under that model, for a
given number of bidders. The last part clears a one-bidder auction at
reserve 0 and at the chosen reserve. With one bidder there is no second
score, so the reserve alone sets the winner's payment.
"""

from __future__ import annotations

import vickrey


def main() -> None:
    atoms = [(20.0, 0.25), (50.0, 0.45), (80.0, 0.30)]
    for n in [1, 2, 6]:
        r = vickrey.optimal_reserve_score(atoms, n)
        print(
            f"{n} bidder{'s' if n > 1 else ''}: reserve {r.reserve_score:.2f}, expected surplus "
            f"{r.expected_principal_surplus:.2f}, sale probability {r.sale_probability:.3f}"
        )

    samples = [20.0, 50.0, 50.0, 80.0]
    print(f"atoms from samples {samples}: {vickrey.empirical_score_atoms(samples)}")

    reserve = vickrey.optimal_reserve_score(atoms, 1).reserve_score
    bid = vickrey.AttributeBid("only_vendor", quality=0.95, latency=1.0, ask_price=5.0)
    for reserve_score in [0.0, reserve]:
        auction = vickrey.ScoreAuction(quality_weight=100.0, latency_weight=1.0, reserve_score=reserve_score)
        res = auction.clear([bid])
        print(
            f"one bidder at reserve {reserve_score:.2f}: winner {res.winner_id}, "
            f"payment {res.clearing_payment:.2f}, principal surplus {res.principal_net_surplus:.2f}"
        )


if __name__ == "__main__":
    main()
