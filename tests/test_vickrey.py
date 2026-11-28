"""Tests for vickrey Che second-score auctions, combinatorial VCG, and anti-shirking escrows."""

from __future__ import annotations

import math
import pickle

import pytest

import vickrey


def test_che_second_score_truthfulness_and_pickle() -> None:
    auction = vickrey.ScoreAuction(
        quality_weight=100.0,
        quality_exponent=1.0,
        latency_weight=2.0,
        latency_exponent=1.0,
        reserve_score=10.0,
        min_quality=0.60,
        max_latency=8.0,
    )
    rival = vickrey.AttributeBid("b", quality=0.90, latency=2.0, ask_price=26.0)  # score = 60
    res = auction.clear(
        [vickrey.AttributeBid("a", quality=0.95, latency=1.5, ask_price=12.0), rival]
    )
    assert res.winner_id == "a"
    assert math.isclose(res.clearing_payment, 32.0, abs_tol=1e-12)
    assert math.isclose(res.information_rent, 20.0, abs_tol=1e-12)
    assert math.isclose(res.principal_net_surplus, 60.0, abs_tol=1e-12)

    restored = pickle.loads(pickle.dumps(auction))
    assert math.isclose(restored.clear([rival]).clearing_payment, 76.0, abs_tol=1e-12)


def test_combinatorial_vcg_clarke_pivot_payments() -> None:
    tasks = ["parse", "prove", "format"]
    bids = [
        vickrey.PackageBid("b1", "pkg_bundle", ["parse", "prove"], ask_cost=14.0),
        vickrey.PackageBid("b2", "pkg_parse", ["parse"], ask_cost=9.0),
        vickrey.PackageBid("b3", "pkg_prove", ["prove"], ask_cost=9.0),
        vickrey.PackageBid("b4", "pkg_fmt", ["format"], ask_cost=4.0),
        vickrey.PackageBid("b5", "pkg_fmt2", ["format"], ask_cost=6.5),
    ]
    out = vickrey.procure_vcg(tasks, bids, reserve_cost_per_task=25.0)
    assert math.isclose(out.total_social_cost, 18.0, abs_tol=1e-12)
    assert math.isclose(out.vcg_payments["b1"], 18.0, abs_tol=1e-12)
    assert math.isclose(out.vcg_payments["b4"], 6.5, abs_tol=1e-12)


def test_moral_hazard_escrow_incentive_compatibility_and_validation() -> None:
    esc = vickrey.design_escrow(
        honest_cost=10.0,
        shirk_cost=2.0,
        max_slash_bond=2.0,
        audit_probability=0.10,
        fp_rate=0.05,
        fn_rate=0.35,
    )
    assert esc.limited_liability_rent > 2.0
    assert math.isclose(esc.incentive_margin, 0.0, abs_tol=1e-11)

    opt = vickrey.optimize_escrow_schedule(
        honest_cost=10.0,
        shirk_cost=2.0,
        max_slash_bond=6.0,
        audit_cost=2.0,
        fp_rate=0.05,
        fn_rate=0.35,
    )
    assert 0.0 < opt.audit_probability < 1.0
    assert opt.total_governance_cost < 15.0

    with pytest.raises(ValueError, match="Uninformative|verifier"):
        vickrey.design_escrow(10.0, 2.0, 5.0, 0.5, fp_rate=0.6, fn_rate=0.5)
