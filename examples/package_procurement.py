"""Buy three tasks from contractors who bid on bundles, with VCG payments.

Four contractors bid on packages of tasks. A contractor can win at most one
of its packages. Any task nobody covers falls back to an in-house cost of
100 per task. `procure_vcg` picks the cheapest cover and pays each winner
its Clarke pivot amount. That is what the cheapest cover would cost without
the winner, minus what the other winners cost in the chosen cover.
"""

from __future__ import annotations

from vickrey import PackageBid, procure_vcg

TASKS = ["summarize", "translate", "review"]
BIDS = [
    PackageBid("alpha", "alpha_all", ["summarize", "translate", "review"], 90.0),
    PackageBid("beta", "beta_pair", ["summarize", "translate"], 50.0),
    PackageBid("gamma", "gamma_review", ["review"], 30.0),
    PackageBid("delta", "delta_summary", ["summarize"], 35.0),
    PackageBid("delta", "delta_pair", ["translate", "review"], 48.0),
]


def show(label: str, tasks: list[str], fallback: float) -> None:
    result = procure_vcg(tasks, BIDS, reserve_cost_per_task=fallback)
    print(f"{label}")
    print(f"  winners: {result.winning_bidders}")
    print(f"  payments: {result.vcg_payments}")
    print(f"  fallback tasks: {result.fallback_tasks}")
    print(
        f"  winning asks {result.total_winning_asks:.2f}  VCG spend {result.total_vcg_spend:.2f}  "
        f"social cost {result.total_social_cost:.2f}  overpayment ratio {result.overpayment_ratio:.4f}"
    )


def main() -> None:
    show("three tasks, fallback 100 per task", TASKS, 100.0)
    show("four tasks, nobody bids on audit, fallback 60 per task", TASKS + ["audit"], 60.0)


if __name__ == "__main__":
    main()
