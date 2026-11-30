//! Phase 2 v0.4.0 upgrade oracles for `vickrey`: the optimal
//! Myerson-style reserve score under a known score distribution.
//!
//! The solver's order-statistic surplus formula is checked
//! against a brute-force enumeration of every draw tuple (the
//! auction rule applied outcome by outcome), against the
//! classical Myerson reserve for a uniform score distribution,
//! and against dominance over the no-reserve and never-sell
//! baselines.

use vickrey::{empirical_score_atoms, optimal_reserve_score, VickreyError};

/// Brute-force expected principal surplus at reserve `r`:
/// enumerate all `n`-tuples of atom draws with their
/// probabilities and apply the Che benchmark rule directly.
fn brute_surplus(atoms: &[(f64, f64)], n: usize, outside: f64, r: f64) -> f64 {
    let mut total = 0.0;
    let m = atoms.len();
    let mut idx = vec![0usize; n];
    loop {
        let mut prob = 1.0;
        let mut draws: Vec<f64> = Vec::with_capacity(n);
        for &i in &idx {
            prob *= atoms[i].1;
            draws.push(atoms[i].0);
        }
        draws.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        let payoff = if draws[0] < r {
            outside
        } else if n == 1 {
            r
        } else {
            r.max(draws[1])
        };
        total += prob * payoff;
        // odometer
        let mut pos = n;
        loop {
            if pos == 0 {
                return total;
            }
            pos -= 1;
            idx[pos] += 1;
            if idx[pos] < m {
                break;
            }
            idx[pos] = 0;
        }
    }
}

type Atoms = Vec<(f64, f64)>;

#[test]
fn solver_matches_brute_force_on_small_distributions() {
    let cases: Vec<(Atoms, usize, f64)> = vec![
        (vec![(0.1, 0.5), (0.5, 0.3), (0.9, 0.2)], 2, 0.0),
        (vec![(0.1, 0.5), (0.5, 0.3), (0.9, 0.2)], 3, 0.25),
        (vec![(-1.0, 0.25), (0.0, 0.25), (2.0, 0.5)], 2, -0.5),
        (vec![(0.2, 0.5), (0.9, 0.5)], 1, 0.0),
        (vec![(0.2, 0.5), (0.9, 0.5)], 4, 0.1),
        (vec![(3.0, 1.0)], 3, 1.0),
    ];
    for (atoms, n, outside) in cases {
        let res = optimal_reserve_score(&atoms, n, outside).unwrap();
        let at_opt = brute_surplus(&atoms, n, outside, res.reserve_score);
        assert!(
            (at_opt - res.expected_principal_surplus).abs() <= 1e-9,
            "surplus mismatch: solver {} vs brute {at_opt} (atoms {atoms:?}, n {n})",
            res.expected_principal_surplus
        );
        // No candidate reserve (atoms, outside, extremes) beats it.
        let mut cands: Vec<f64> = atoms.iter().map(|a| a.0).collect();
        cands.extend([outside, -50.0, 50.0]);
        for r in cands {
            let s = brute_surplus(&atoms, n, outside, r);
            assert!(
                res.expected_principal_surplus >= s - 1e-9,
                "reserve {r} beats the optimum: {s} > {} (atoms {atoms:?}, n {n})",
                res.expected_principal_surplus
            );
        }
        assert!(res.sale_probability >= 0.0 && res.sale_probability <= 1.0);
        assert_eq!(res.num_bidders, n);
    }
}

#[test]
fn uniform_scores_recover_the_myerson_reserve() {
    // 2,000 equal bins on [0, 1]: the classical optimal reserve
    // for a uniform value distribution is (1 + outside) / 2.
    let m = 2000;
    let atoms: Vec<(f64, f64)> = (0..m)
        .map(|k| ((k as f64 + 0.5) / m as f64, 1.0 / m as f64))
        .collect();
    for (outside, want) in [(0.0, 0.5), (0.4, 0.7)] {
        for n in [2usize, 5] {
            let res = optimal_reserve_score(&atoms, n, outside).unwrap();
            assert!(
                (res.reserve_score - want).abs() <= 0.01,
                "n {n} outside {outside}: reserve {} vs Myerson {want}",
                res.reserve_score
            );
            assert!(res.expected_principal_surplus >= outside);
        }
    }
}

#[test]
fn single_bidder_and_empirical_atoms() {
    let res = optimal_reserve_score(&[(0.2, 0.5), (0.9, 0.5)], 1, 0.0).unwrap();
    assert!((res.reserve_score - 0.9).abs() <= 1e-12);
    assert!((res.expected_principal_surplus - 0.45).abs() <= 1e-12);
    assert!((res.sale_probability - 0.5).abs() <= 1e-12);

    let atoms = empirical_score_atoms(&[1.0, 2.0, 2.0, 3.0]).unwrap();
    assert_eq!(atoms, vec![(1.0, 0.25), (2.0, 0.5), (3.0, 0.25)]);
    // Duplicate atoms in the input merge before solving.
    let merged = optimal_reserve_score(&[(0.5, 0.25), (0.5, 0.25), (1.0, 0.5)], 2, 0.0).unwrap();
    let direct = optimal_reserve_score(&[(0.5, 0.5), (1.0, 0.5)], 2, 0.0).unwrap();
    assert_eq!(merged.reserve_score, direct.reserve_score);
    assert!((merged.expected_principal_surplus - direct.expected_principal_surplus).abs() <= 1e-12);
}

#[test]
fn reserve_validation_fires() {
    assert!(matches!(
        optimal_reserve_score(&[], 2, 0.0),
        Err(VickreyError::InvalidScoreDistribution(_))
    ));
    assert!(matches!(
        optimal_reserve_score(&[(0.5, 0.3)], 2, 0.0),
        Err(VickreyError::InvalidScoreDistribution(_))
    ));
    assert!(matches!(
        optimal_reserve_score(&[(0.5, 1.0)], 0, 0.0),
        Err(VickreyError::InvalidBidderCount(0))
    ));
    assert!(matches!(
        optimal_reserve_score(&[(0.5, 1.0)], 2, f64::NAN),
        Err(VickreyError::InvalidReserveScore(_))
    ));
    assert!(matches!(
        empirical_score_atoms(&[]),
        Err(VickreyError::InvalidScoreDistribution(_))
    ));
    assert!(matches!(
        empirical_score_atoms(&[1.0, f64::INFINITY]),
        Err(VickreyError::InvalidScoreDistribution(_))
    ));
}
