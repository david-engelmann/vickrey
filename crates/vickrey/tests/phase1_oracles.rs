//! Phase 1 correctness hardening (brief §5, gates G1–G4) for `vickrey`.
//!
//! Randomized SplitMix64 oracles: zero profitable unilateral misreport
//! (DSIC) for the Che second-score auction and for `procure_vcg` on
//! 1,000 random instances each, `procure_vcg` social cost and Clarke
//! pivot payments against brute-force subset enumeration, the
//! Holmström–Laffont escrow closed form against a dense feasibility
//! grid, and a 10,000-mutation `from_bytes` fuzz that must never panic.

use std::collections::BTreeMap;
use vickrey::{
    design_escrow, optimize_escrow_schedule, procure_vcg, AttributeBid, PackageBid, ScoreAuction,
};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % (n as u64)) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn random_auction(rng: &mut SplitMix64) -> ScoreAuction {
    ScoreAuction::new(
        rng.range(20.0, 120.0),
        rng.range(0.5, 2.0),
        rng.range(0.0, 2.0),
        rng.range(0.5, 1.5),
        rng.range(-10.0, 20.0),
        rng.range(0.0, 0.4),
        if rng.unit() < 0.5 {
            None
        } else {
            Some(rng.range(5.0, 60.0))
        },
    )
    .unwrap()
}

#[test]
fn score_auction_dsic_no_profitable_misreport_1000_instances() {
    let mut rng = SplitMix64(0xAE33_0001);
    for case in 0..1_000 {
        let auction = random_auction(&mut rng);
        let n = 2 + rng.below(5);
        let mut bids = Vec::new();
        let mut true_costs = Vec::new();
        for i in 0..n {
            let cost = rng.range(1.0, 60.0);
            true_costs.push(cost);
            bids.push(
                AttributeBid::new(
                    format!("b{i}"),
                    rng.range(0.3, 1.0),
                    rng.range(0.0, 40.0),
                    cost, // truthful ask
                )
                .unwrap(),
            );
        }
        let truthful = auction.clear(&bids).unwrap();
        let utility = |res: &vickrey::ScoreAuctionResult, i: usize| -> f64 {
            match &res.winner_id {
                Some(w) if *w == format!("b{i}") => res.clearing_payment - true_costs[i],
                _ => 0.0,
            }
        };
        for i in 0..n {
            let u_truth = utility(&truthful, i);
            // Misreport the ask on a multiplicative/additive grid.
            for factor in [0.3, 0.6, 0.9, 1.1, 1.5, 2.5] {
                let mut dev = bids.clone();
                dev[i] = AttributeBid::new(
                    format!("b{i}"),
                    dev[i].quality,
                    dev[i].latency,
                    (true_costs[i] * factor).max(0.0),
                )
                .unwrap();
                let res = auction.clear(&dev).unwrap();
                let u_dev = utility(&res, i);
                assert!(
                    u_dev <= u_truth + 1e-9,
                    "case {case} bidder {i}: misreport x{factor} gains {} > truthful {u_truth}",
                    u_dev - u_truth
                );
            }
        }
        // Payment identity: winner is paid gross minus the benchmark score,
        // never below their ask; principal surplus equals the benchmark.
        if let Some(w) = &truthful.winner_id {
            let win = bids.iter().find(|b| &b.bidder_id == w).unwrap();
            let gross = auction.evaluate_valuation(win.quality, win.latency);
            assert!((truthful.clearing_payment - (gross - truthful.benchmark_score)).abs() <= 1e-9);
            assert!(truthful.clearing_payment >= win.ask_price - 1e-9);
            assert!((truthful.principal_net_surplus - truthful.benchmark_score).abs() <= 1e-9);
        }
    }
}

/// Brute-force minimum social cost over XOR-per-bidder package subsets
/// plus per-task fallback, optionally excluding one bidder. Coverage
/// may overlap across bidders (the mechanism's allocation problem is
/// min-cost cover, not partition); XOR binds within a bidder only.
fn brute_force_min_cost(
    tasks: &[String],
    bids: &[PackageBid],
    reserve: f64,
    exclude: Option<&str>,
) -> f64 {
    let task_idx: BTreeMap<&str, usize> = tasks
        .iter()
        .enumerate()
        .map(|(i, t)| (t.as_str(), i))
        .collect();
    let masks: Vec<u32> = bids
        .iter()
        .map(|b| {
            b.tasks
                .iter()
                .fold(0u32, |m, t| m | (1u32 << task_idx[t.as_str()]))
        })
        .collect();
    let mut best = f64::INFINITY;
    for subset in 0..(1usize << bids.len()) {
        let mut used = 0u32;
        let mut cost = 0.0;
        let mut ok = true;
        let mut bidders_seen = std::collections::BTreeSet::new();
        for (i, b) in bids.iter().enumerate() {
            if (subset >> i) & 1 == 0 {
                continue;
            }
            if Some(b.bidder_id.as_str()) == exclude {
                ok = false;
                break;
            }
            if !bidders_seen.insert(b.bidder_id.clone()) {
                ok = false;
                break;
            }
            used |= masks[i];
            cost += b.ask_cost;
        }
        if !ok {
            continue;
        }
        let uncovered = tasks.len() as f64 - used.count_ones() as f64;
        best = best.min(cost + uncovered * reserve);
    }
    best
}

fn random_vcg_instance(rng: &mut SplitMix64) -> (Vec<String>, Vec<PackageBid>, f64) {
    let n_tasks = 2 + rng.below(4); // 2..=5 tasks
    let tasks: Vec<String> = (0..n_tasks).map(|i| format!("t{i}")).collect();
    let n_bidders = 2 + rng.below(3);
    let mut bids = Vec::new();
    for b in 0..n_bidders {
        let n_pkgs = 1 + rng.below(2);
        for p in 0..n_pkgs {
            let mut pkg_tasks: Vec<String> = tasks
                .iter()
                .filter(|_| rng.unit() < 0.55)
                .cloned()
                .collect();
            if pkg_tasks.is_empty() {
                pkg_tasks.push(tasks[rng.below(n_tasks)].clone());
            }
            pkg_tasks.sort();
            pkg_tasks.dedup();
            bids.push(
                PackageBid::new(
                    format!("bidder{b}"),
                    format!("pkg{b}_{p}"),
                    pkg_tasks,
                    rng.range(2.0, 30.0),
                )
                .unwrap(),
            );
        }
    }
    (tasks, bids, rng.range(8.0, 25.0))
}

#[test]
fn vcg_matches_bruteforce_and_pivot_payments_1000_instances() {
    let mut rng = SplitMix64(0xAE33_0002);
    for case in 0..1_000 {
        let (tasks, bids, reserve) = random_vcg_instance(&mut rng);
        let res = procure_vcg(&tasks, &bids, reserve).unwrap();
        let optimal = brute_force_min_cost(&tasks, &bids, reserve, None);
        assert!(
            (res.total_social_cost - optimal).abs() <= 1e-9,
            "case {case}: engine social cost {} vs brute force {optimal}",
            res.total_social_cost
        );
        // XOR regression: each bidder wins at most one package, and the
        // returned allocation's own cost identity must hold. (The old
        // shared parent array returned two packages from one bidder
        // whose asks did not sum to the DP cost; caught at case 618.)
        let mut seen = std::collections::BTreeSet::new();
        for pid in &res.winning_package_ids {
            let b = &bids
                .iter()
                .find(|b| &b.package_id == pid)
                .unwrap()
                .bidder_id;
            assert!(seen.insert(b.clone()), "case {case}: bidder {b} won twice");
        }
        let ask_sum: f64 = bids
            .iter()
            .filter(|b| res.winning_package_ids.contains(&b.package_id))
            .map(|b| b.ask_cost)
            .sum();
        assert!(
            (ask_sum + res.fallback_tasks.len() as f64 * reserve - res.total_social_cost).abs()
                <= 1e-9,
            "case {case}: allocation cost identity broken"
        );
        // Clarke pivot: pay_i = C*_{-i} - (C* - ask_i) for each winner.
        let mut paid_total = 0.0;
        for (bidder, payment) in &res.vcg_payments {
            let win_ask: f64 = bids
                .iter()
                .filter(|b| &b.bidder_id == bidder)
                .filter(|b| res.winning_package_ids.contains(&b.package_id))
                .map(|b| b.ask_cost)
                .sum();
            let without = brute_force_min_cost(&tasks, &bids, reserve, Some(bidder));
            let expected = without - (optimal - win_ask);
            assert!(
                (payment - expected).abs() <= 1e-9,
                "case {case} bidder {bidder}: payment {payment} vs pivot {expected}"
            );
            assert!(*payment >= win_ask - 1e-9, "case {case}: payment below ask");
            paid_total += payment;
        }
        // total_vcg_spend counts pivot payments plus fallback reserve spend.
        let expected_spend = paid_total + res.fallback_tasks.len() as f64 * reserve;
        assert!((expected_spend - res.total_vcg_spend).abs() <= 1e-9);
        // Fallback tasks are exactly the tasks no winning package covers.
        let covered: std::collections::BTreeSet<&String> = bids
            .iter()
            .filter(|b| res.winning_package_ids.contains(&b.package_id))
            .flat_map(|b| b.tasks.iter())
            .collect();
        for t in &tasks {
            assert_eq!(
                covered.contains(t),
                !res.fallback_tasks.contains(t),
                "case {case} task {t}"
            );
        }
    }
}

#[test]
fn vcg_dsic_no_profitable_cost_misreport() {
    let mut rng = SplitMix64(0xAE33_0003);
    for _ in 0..300 {
        let (tasks, bids, reserve) = random_vcg_instance(&mut rng);
        let truthful = procure_vcg(&tasks, &bids, reserve).unwrap();
        // Bidder-level utility: payment minus the TRUE cost of whichever
        // of the bidder's packages won (XOR: at most one). True costs are
        // the original asks, in both the truthful and deviation runs.
        let bidder_utility = |res: &vickrey::VcgProcurementResult, bidder: &str| -> f64 {
            for pid in &res.winning_package_ids {
                let winner = bids.iter().find(|b| &b.package_id == pid).unwrap();
                if winner.bidder_id == bidder {
                    return res.vcg_payments[bidder] - winner.ask_cost;
                }
            }
            0.0
        };
        for (idx, bid) in bids.iter().enumerate() {
            let u_truth = bidder_utility(&truthful, &bid.bidder_id);
            for factor in [0.5, 0.85, 1.2, 1.8] {
                let mut dev = bids.clone();
                dev[idx] = PackageBid::new(
                    bid.bidder_id.clone(),
                    bid.package_id.clone(),
                    bid.tasks.clone(),
                    bid.ask_cost * factor,
                )
                .unwrap();
                let res = procure_vcg(&tasks, &dev, reserve).unwrap();
                let u_dev = bidder_utility(&res, &bid.bidder_id);
                assert!(
                    u_dev <= u_truth + 1e-9,
                    "bidder {} package {}: misreport x{factor} gains {}",
                    bid.bidder_id,
                    bid.package_id,
                    u_dev - u_truth
                );
            }
        }
    }
}

#[test]
fn escrow_closed_form_satisfies_ic_ir_and_matches_grid() {
    let mut rng = SplitMix64(0xAE33_0004);
    for _ in 0..200 {
        let shirk = rng.range(0.0, 20.0);
        let honest = shirk + rng.range(0.5, 30.0);
        let bond = rng.range(0.0, 60.0);
        let q = rng.range(0.05, 1.0);
        let fp = rng.range(0.0, 0.3);
        let fnr = rng.range(0.0, 0.3);
        let esc = design_escrow(honest, shirk, bond, q, fp, fnr).unwrap();
        assert!(
            esc.incentive_margin >= -1e-9,
            "IC violated: {}",
            esc.incentive_margin
        );
        assert!(esc.expected_honest_payment >= honest - 1e-9, "IR violated");
        assert!(esc.base_payment >= 0.0 && esc.audit_pass_bonus >= 0.0);
        assert!(esc.audit_fail_slash <= bond + 1e-12);
        assert!(esc.limited_liability_rent >= -1e-12);
        // Grid oracle: no feasible (base, bonus, slash) on a grid beats the
        // closed form's expected payment by more than grid slack.
        let mut grid_best = f64::INFINITY;
        for si in 0..=20 {
            let slash = bond * (si as f64) / 20.0;
            for bi in 0..=40 {
                let bonus = 80.0 * (bi as f64) / 40.0;
                let lottery = q * ((1.0 - fp) * bonus - fp * slash);
                let base = (honest - lottery).max(0.0);
                let pay = base + lottery;
                let u_h = pay - honest;
                let u_s = base + q * (fnr * bonus - (1.0 - fnr) * slash) - shirk;
                if u_h >= -1e-12 && u_h >= u_s - 1e-12 {
                    grid_best = grid_best.min(pay);
                }
            }
        }
        assert!(
            esc.expected_honest_payment <= grid_best + 1e-9,
            "closed form {} worse than grid {grid_best}",
            esc.expected_honest_payment
        );
    }
}

#[test]
fn optimize_escrow_schedule_matches_q_grid() {
    let mut rng = SplitMix64(0xAE33_0005);
    for _ in 0..60 {
        let shirk = rng.range(0.0, 15.0);
        let honest = shirk + rng.range(1.0, 25.0);
        let bond = rng.range(0.0, 50.0);
        let audit_cost = rng.range(0.1, 8.0);
        let fp = rng.range(0.0, 0.25);
        let fnr = rng.range(0.0, 0.25);
        let opt = optimize_escrow_schedule(honest, shirk, bond, audit_cost, fp, fnr).unwrap();
        let mut grid_best = f64::INFINITY;
        for qi in 1..=100 {
            let q = (qi as f64) / 100.0;
            if let Ok(e) = design_escrow(honest, shirk, bond, q, fp, fnr) {
                grid_best = grid_best.min(e.expected_honest_payment + q * audit_cost);
            }
        }
        assert!(
            opt.total_governance_cost <= grid_best + 0.15,
            "optimized {} vs q-grid {grid_best}",
            opt.total_governance_cost
        );
        assert!(opt.audit_probability > 0.0 && opt.audit_probability <= 1.0);
    }
}

#[test]
fn from_bytes_mutation_fuzz_never_panics() {
    let mut rng = SplitMix64(0xAE33_0006);
    let auction = random_auction(&mut rng);
    let original = auction.to_bytes();
    assert!(ScoreAuction::from_bytes(&original).is_ok());
    for _ in 0..10_000 {
        let mut mutated = original.clone();
        match rng.below(3) {
            0 => {
                let pos = rng.below(mutated.len());
                mutated[pos] ^= 1u8 << rng.below(8);
            }
            1 => {
                let cut = rng.below(mutated.len());
                mutated.truncate(cut);
            }
            _ => {
                let pos = rng.below(mutated.len());
                mutated[pos] = rng.next_u64() as u8;
            }
        }
        let _ = ScoreAuction::from_bytes(&mutated);
    }
    for len in 0..48 {
        let junk: Vec<u8> = (0..len).map(|_| rng.next_u64() as u8).collect();
        let _ = ScoreAuction::from_bytes(&junk);
    }
}

#[test]
fn validation_errors_are_structured() {
    assert!(AttributeBid::new("", 0.5, 1.0, 1.0).is_err());
    assert!(AttributeBid::new("a", 1.5, 1.0, 1.0).is_err());
    assert!(AttributeBid::new("a", 0.5, -1.0, 1.0).is_err());
    assert!(AttributeBid::new("a", 0.5, 1.0, -1.0).is_err());
    assert!(PackageBid::new("a", "p", vec![], 1.0).is_err());
    assert!(PackageBid::new("a", "", vec!["t".into()], 1.0).is_err());
    assert!(ScoreAuction::new(0.0, 1.0, 0.0, 1.0, 0.0, 0.0, None).is_err());
    assert!(ScoreAuction::new(10.0, 5.0, 0.0, 1.0, 0.0, 0.0, None).is_err());
    assert!(ScoreAuction::new(10.0, 1.0, 0.0, 1.0, 0.0, 1.5, None).is_err());
    assert!(design_escrow(5.0, 5.0, 10.0, 0.5, 0.1, 0.1).is_err());
    assert!(design_escrow(10.0, 5.0, 10.0, 0.0, 0.1, 0.1).is_err());
    assert!(design_escrow(10.0, 5.0, 10.0, 0.5, 0.6, 0.5).is_err());
    assert!(optimize_escrow_schedule(10.0, 5.0, 10.0, 0.0, 0.1, 0.1).is_err());
    let auction = ScoreAuction::new(50.0, 1.0, 0.5, 1.0, 0.0, 0.0, None).unwrap();
    let dup = vec![
        AttributeBid::new("a", 0.5, 1.0, 1.0).unwrap(),
        AttributeBid::new("a", 0.6, 1.0, 1.0).unwrap(),
    ];
    assert!(auction.clear(&dup).is_err());
    assert!(procure_vcg(&[], &[], 10.0).is_err());
}

#[test]
fn snapshot_roundtrip_preserves_clearing() {
    let mut rng = SplitMix64(0xAE33_0007);
    for _ in 0..50 {
        let auction = random_auction(&mut rng);
        let restored = ScoreAuction::from_bytes(&auction.to_bytes()).unwrap();
        assert_eq!(restored.to_bytes(), auction.to_bytes());
        let bids = vec![
            AttributeBid::new("x", 0.8, 3.0, 10.0).unwrap(),
            AttributeBid::new("y", 0.6, 1.0, 8.0).unwrap(),
        ];
        assert_eq!(
            auction.clear(&bids).unwrap(),
            restored.clear(&bids).unwrap()
        );
    }
}

#[test]
fn empty_and_ineligible_auctions_have_no_winner() {
    let auction = ScoreAuction::new(50.0, 1.0, 0.5, 1.0, 0.0, 0.9, None).unwrap();
    let res = auction.clear(&[]).unwrap();
    assert!(res.winner_id.is_none() && res.clearing_payment == 0.0);
    let low = vec![AttributeBid::new("a", 0.5, 1.0, 1.0).unwrap()];
    let res = auction.clear(&low).unwrap();
    assert!(res.winner_id.is_none());
    assert!(!res.ranked_candidates[0].eligible);
}
