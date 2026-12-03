# How a vickrey auction clears

This page works the README's quickstart auction by hand, using the second-score rule from the README's [Why section](../README.md#why-vickrey-exists). The Python block at the end prints every number below and checks it against `ScoreAuction.clear`.

## Valuation and score

The principal values a delivery of quality q and latency d at V(q, d) = 100 q minus 2.5 d, set by `quality_weight=100` and `latency_weight=2.5` with both exponents at 1. A bid's score is V minus its ask. Bids below `min_quality=0.70` or above `max_latency=10` are not eligible.

| Bidder | Quality | Latency | V | Ask | Score |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `frontier_fast` | 0.96 | 1.8 | 96 minus 4.5 = 91.50 | 14.00 | 77.50 |
| `mid_model` | 0.86 | 2.4 | 86 minus 6 = 80.00 | 9.00 | 71.00 |
| `cheap_slow` | 0.74 | 6.0 | 74 minus 15 = 59.00 | 3.00 | 56.00 |

## Winner and payment

The highest score wins, so `frontier_fast` wins even though it asks the most. It is paid enough to bring its score down to the runner-up's, 91.50 minus 71.00 = 20.50, which is the `clearing_payment` the quickstart prints. The `benchmark_score` is the runner-up's 71.00, and the principal keeps exactly that much surplus. The winner's information rent is the payment minus its ask, 20.50 minus 14.00 = 6.50.

The winner's own ask does not appear in the payment. Asking 10 or 18 instead of 14 would change its rent but not what it is paid, as long as it still has the highest score.

## Many auctions at once

`clear_batch` clears several bid lists with the same rules. Without `frontier_fast`, `mid_model` wins and is paid 80.00 minus 56.00 = 24.00.

## Check it yourself

With the virtual environment from the README's Python install active, run this block.

```python
import vickrey

auction = vickrey.ScoreAuction(quality_weight=100.0, latency_weight=2.5, min_quality=0.70, max_latency=10.0)
bids = [
    vickrey.AttributeBid("frontier_fast", quality=0.96, latency=1.8, ask_price=14.0),
    vickrey.AttributeBid("mid_model", quality=0.86, latency=2.4, ask_price=9.0),
    vickrey.AttributeBid("cheap_slow", quality=0.74, latency=6.0, ask_price=3.0),
]
for b in bids:
    v = 100.0 * b.quality - 2.5 * b.latency
    print(f"{b.bidder_id:<14} V {v:6.2f}  ask {b.ask_price:5.2f}  score {v - b.ask_price:6.2f}  library V {auction.evaluate_valuation(b.quality, b.latency):6.2f}")

res = auction.clear(bids)
print(f"winner {res.winner_id}, payment {res.clearing_payment:.2f} = 91.50 - {res.benchmark_score:.2f}")
print(f"information rent {res.information_rent:.2f}, principal surplus {res.principal_net_surplus:.2f}")

batch = auction.clear_batch([bids, bids[1:]])
print("clear_batch:", [(r.winner_id, round(r.clearing_payment, 2)) for r in batch])
```

Output:

```text
frontier_fast  V  91.50  ask 14.00  score  77.50  library V  91.50
mid_model      V  80.00  ask  9.00  score  71.00  library V  80.00
cheap_slow     V  59.00  ask  3.00  score  56.00  library V  59.00
winner frontier_fast, payment 20.50 = 91.50 - 71.00
information rent 6.50, principal surplus 71.00
clear_batch: [('frontier_fast', 20.5), ('mid_model', 24.0)]
```
