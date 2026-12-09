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


def test_vcg_xor_one_package_per_bidder_regression() -> None:
    # Regression for the DP parent-pointer bug caught by the Phase 1
    # brute-force oracle: bidder2 offers two packages; the XOR optimum
    # pairs bidder1's {t0} with bidder2's {t1} at 14.74038958522519.
    # The buggy reconstruction returned both of bidder2's packages
    # (asks summing to 13.66) against a DP cost of 14.74.
    bids = [
        vickrey.PackageBid("bidder0", "pkg0_0", ["t0", "t1"], ask_cost=19.934853779550856),
        vickrey.PackageBid("bidder1", "pkg1_0", ["t0"], ask_cost=3.167289362231051),
        vickrey.PackageBid("bidder2", "pkg2_0", ["t1"], ask_cost=11.573100222994139),
        vickrey.PackageBid("bidder2", "pkg2_1", ["t0"], ask_cost=2.082683180046178),
    ]
    res = vickrey.procure_vcg(["t0", "t1"], bids, reserve_cost_per_task=19.279175400974598)
    assert sorted(res.winning_package_ids) == ["pkg1_0", "pkg2_0"]
    assert math.isclose(res.total_social_cost, 14.74038958522519, abs_tol=1e-9)
    ask_sum = 3.167289362231051 + 11.573100222994139
    assert math.isclose(ask_sum, res.total_social_cost, abs_tol=1e-9)
    assert math.isclose(res.vcg_payments["bidder1"], 8.361753556556717, abs_tol=1e-9)
    assert math.isclose(res.vcg_payments["bidder2"], 16.767564417319804, abs_tol=1e-9)


def test_vcg_fallback_when_packages_too_expensive() -> None:
    bids = [vickrey.PackageBid("a", "p1", ["t0"], ask_cost=100.0)]
    res = vickrey.procure_vcg(["t0", "t1"], bids, reserve_cost_per_task=10.0)
    assert res.winning_package_ids == []
    assert res.fallback_tasks == ["t0", "t1"]
    assert math.isclose(res.total_social_cost, 20.0, abs_tol=1e-12)


def test_score_auction_reserve_and_eligibility() -> None:
    auction = vickrey.ScoreAuction(
        quality_weight=80.0,
        quality_exponent=1.0,
        latency_weight=1.5,
        latency_exponent=1.0,
        reserve_score=5.0,
        min_quality=0.9,
    )
    bids = [
        vickrey.AttributeBid("low-q", quality=0.5, latency=1.0, ask_price=1.0),
        vickrey.AttributeBid("ok", quality=0.95, latency=2.0, ask_price=10.0),
    ]
    res = auction.clear(bids)
    assert res.winner_id == "ok"
    assert res.ranked_candidates[1].eligible is False


def test_score_auction_no_bids_no_winner() -> None:
    auction = vickrey.ScoreAuction(quality_weight=80.0, latency_weight=1.5, reserve_score=5.0)
    res = auction.clear([])
    assert res.winner_id is None
    assert res.clearing_payment == 0.0


def test_bid_validation_errors() -> None:
    with pytest.raises(ValueError):
        vickrey.AttributeBid("", quality=0.5, latency=1.0, ask_price=1.0)
    with pytest.raises(ValueError):
        vickrey.AttributeBid("a", quality=1.5, latency=1.0, ask_price=1.0)
    with pytest.raises(ValueError):
        vickrey.AttributeBid("a", quality=0.5, latency=-1.0, ask_price=1.0)
    with pytest.raises(ValueError):
        vickrey.PackageBid("a", "p", [], ask_cost=1.0)
    with pytest.raises(ValueError):
        vickrey.ScoreAuction(quality_weight=0.0, latency_weight=1.0, reserve_score=0.0)
    auction = vickrey.ScoreAuction(quality_weight=80.0, latency_weight=1.5, reserve_score=0.0)
    dup = [
        vickrey.AttributeBid("a", quality=0.5, latency=1.0, ask_price=1.0),
        vickrey.AttributeBid("a", quality=0.6, latency=1.0, ask_price=1.0),
    ]
    with pytest.raises(ValueError):
        auction.clear(dup)


def test_escrow_grid_dominance_spot_check() -> None:
    esc = vickrey.design_escrow(
        honest_cost=10.0, shirk_cost=4.0, max_slash_bond=20.0,
        audit_probability=0.5, fp_rate=0.05, fn_rate=0.1,
    )
    assert esc.incentive_margin >= -1e-9  # IC binds exactly; dust is fp error
    assert esc.expected_honest_payment >= 10.0 - 1e-9
    assert esc.audit_fail_slash <= 20.0
    assert esc.base_payment >= 0.0


def test_optimize_escrow_schedule_bounds() -> None:
    opt = vickrey.optimize_escrow_schedule(
        honest_cost=10.0, shirk_cost=4.0, max_slash_bond=20.0,
        audit_cost=2.0, fp_rate=0.05, fn_rate=0.1,
    )
    assert 0.0 < opt.audit_probability <= 1.0
    at_full = vickrey.design_escrow(
        honest_cost=10.0, shirk_cost=4.0, max_slash_bond=20.0,
        audit_probability=1.0, fp_rate=0.05, fn_rate=0.1,
    )
    assert opt.total_governance_cost <= at_full.expected_honest_payment + 2.0 + 1e-9


def test_optimal_reserve_score_uniform_and_single_bidder() -> None:
    atoms = [((k + 0.5) / 200.0, 1.0 / 200.0) for k in range(200)]
    res = vickrey.optimal_reserve_score(atoms, 3, outside_option=0.0)
    assert abs(res.reserve_score - 0.5) <= 0.01
    assert 0.0 < res.sale_probability < 1.0
    assert res.expected_principal_surplus > 0.0
    assert res.num_bidders == 3

    single = vickrey.optimal_reserve_score([(0.2, 0.5), (0.9, 0.5)], 1)
    assert abs(single.reserve_score - 0.9) <= 1e-12
    assert abs(single.expected_principal_surplus - 0.45) <= 1e-12


def test_empirical_score_atoms_and_validation() -> None:
    atoms = vickrey.empirical_score_atoms([1.0, 2.0, 2.0, 3.0])
    assert atoms == [(1.0, 0.25), (2.0, 0.5), (3.0, 0.25)]
    with pytest.raises(ValueError):
        vickrey.optimal_reserve_score([], 2)
    with pytest.raises(ValueError):
        vickrey.optimal_reserve_score([(0.5, 1.0)], 0)
    with pytest.raises(ValueError):
        vickrey.empirical_score_atoms([])

def test_version() -> None:
    import vickrey
    assert isinstance(vickrey.__version__, str)
    assert vickrey.__version__ == "0.4.2"
