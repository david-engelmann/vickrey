# vickrey examples

Each script runs as is with the virtual environment from the [README's Python install](../README.md#python-build-from-a-clone) active, for example `python examples/quickstart.py`. The README shows the output of the first two scripts, and this page shows the output of the others.

| Script | What it shows |
| :--- | :--- |
| [quickstart.py](./quickstart.py) | A three-bid second-score auction and an escrow schedule from `optimize_escrow_schedule` |
| [reserve_score.py](./reserve_score.py) | `optimal_reserve_score` for 1, 2 and 6 bidders, `empirical_score_atoms`, and a one-bidder auction with and without the reserve |
| [package_procurement.py](./package_procurement.py) | `procure_vcg` buying three tasks from bundle bids, then a fourth task nobody bids on |
| [escrow_with_noisy_audits.py](./escrow_with_noisy_audits.py) | `design_escrow` terms at a fixed audit rate as the audit's own error rates grow |

The Rust example is [crates/vickrey/examples/quickstart.rs](../crates/vickrey/examples/quickstart.rs), run with `cargo run -q -p vickrey --example quickstart`. [docs/how-it-works.md](../docs/how-it-works.md) works the quickstart auction by hand.

## Package procurement

```sh
python examples/package_procurement.py
```

Output:

```text
three tasks, fallback 100 per task
  winners: {'beta': 'beta_pair', 'gamma': 'gamma_review'}
  payments: {'beta': 60.0, 'gamma': 40.0}
  fallback tasks: []
  winning asks 80.00  VCG spend 100.00  social cost 80.00  overpayment ratio 1.2500
four tasks, nobody bids on audit, fallback 60 per task
  winners: {'beta': 'beta_pair', 'gamma': 'gamma_review'}
  payments: {'beta': 60.0, 'gamma': 40.0}
  fallback tasks: ['audit']
  winning asks 80.00  VCG spend 160.00  social cost 140.00  overpayment ratio 1.1429
```

`beta` and `gamma` cover the three tasks for asks of 80. Without `beta` the cheapest cover is `alpha` at 90, and `gamma` costs 30 in the chosen cover, so `beta` is paid 90 minus 30 = 60. Without `gamma` the cheapest cover is again `alpha` at 90, and `beta` costs 50, so `gamma` is paid 40. With a fourth task nobody bids on, that task falls back to the in-house cost of 60 and the winners and their payments do not change.

## Escrow with a noisy audit

```sh
python examples/escrow_with_noisy_audits.py
```

Output:

```text
perfect audit     base 9.0000  bonus 4.0000  slash 20.0000  expected honest pay 10.0000  incentive margin 0.0000  rent 0.0000
fp 0.05, fn 0.10  base 8.2941  bonus 8.2353  slash 20.0000  expected honest pay 10.0000  incentive margin 0.0000  rent 0.0000
fp 0.10, fn 0.30  base 6.0000  bonus 20.0000  slash 20.0000  expected honest pay 10.0000  incentive margin 0.0000  rent 0.0000
```

The expected pay for honest work stays at its cost of 10 and the incentive margin stays at 0, so honest work pays exactly as well as shirking. As the audit gets noisier, a pass says less about the work, so the contract moves pay from the base payment into the pass bonus. The base payment falls from 9 to 6 while the bonus rises from 4 to 20. The slash stays at the bond cap of 20 throughout.
