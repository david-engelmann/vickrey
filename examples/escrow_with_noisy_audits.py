"""How escrow terms change when the audit itself makes mistakes.

A contractor's honest work costs 10 and shirking costs 4, so it saves 6 by
shirking. The buyer audits a quarter of the jobs and can hold back a bond of
at most 20. `design_escrow` sets a base payment, a bonus on a passed audit
and a slash on a failed one, so that honest work pays at least as well as
shirking. `fp_rate` is the chance an honest job fails the audit, and
`fn_rate` is the chance a shirked job passes.
"""

from __future__ import annotations

from vickrey import design_escrow

VERIFIERS = [
    ("perfect audit", 0.0, 0.0),
    ("fp 0.05, fn 0.10", 0.05, 0.10),
    ("fp 0.10, fn 0.30", 0.10, 0.30),
]


def main() -> None:
    for label, fp_rate, fn_rate in VERIFIERS:
        escrow = design_escrow(
            honest_cost=10.0,
            shirk_cost=4.0,
            max_slash_bond=20.0,
            audit_probability=0.25,
            fp_rate=fp_rate,
            fn_rate=fn_rate,
        )
        print(
            f"{label:<17} base {escrow.base_payment:.4f}  bonus {escrow.audit_pass_bonus:.4f}  "
            f"slash {escrow.audit_fail_slash:.4f}  expected honest pay {escrow.expected_honest_payment:.4f}  "
            f"incentive margin {round(escrow.incentive_margin, 4) + 0.0:.4f}  rent {escrow.limited_liability_rent:.4f}"
        )


if __name__ == "__main__":
    main()
