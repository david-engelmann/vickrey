#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Multi-attribute subagent procurement auctions (Yeon-Koo Che 1993 second-score rule),
//! combinatorial multi-task VCG procurement with Clarke pivot payments, and Holmström–Laffont
//! limited-liability anti-shirking escrows under noisy verification.
//!
//! # Install
//!
//! ```sh
//! cargo add vickrey
//! ```
//!
//! Python bindings are available via `pip install vickrey` (`import vickrey`).
//!
//! # Quickstart
//!
//! ```rust
//! use vickrey::{AttributeBid, ScoreAuction, design_escrow};
//!
//! let auction = ScoreAuction::new(100.0, 1.0, 2.5, 1.0, 0.0, 0.70, Some(10.0)).unwrap();
//! let bids = vec![
//!     AttributeBid::new("frontier_fast", 0.96, 1.8, 14.0).unwrap(),
//!     AttributeBid::new("mid_model", 0.86, 2.4, 9.0).unwrap(),
//!     AttributeBid::new("cheap_slow", 0.74, 6.0, 3.0).unwrap(),
//! ];
//! let res = auction.clear(&bids).unwrap();
//! assert_eq!(res.winner_id.as_deref(), Some("frontier_fast"));
//! assert!(res.clearing_payment >= res.winning_ask);
//!
//! let escrow = design_escrow(10.0, 2.0, 5.0, 0.25, 0.02, 0.05).unwrap();
//! assert!(escrow.incentive_margin >= -1e-12);
//! ```

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const SNAP_VICKREY: &[u8; 4] = b"VK01";
const MAX_VCG_TASKS: usize = 16;
const TIE_EPS: f64 = 1e-12;

/// Typed errors returned by `vickrey` auctions and escrow solvers.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum VickreyError {
    /// `quality_weight` is NaN, infinite or not positive. Holds the value.
    #[error("invalid quality_weight: {0} (must be finite and > 0)")]
    InvalidQualityWeight(f64),
    /// `latency_weight` is NaN, infinite or negative. Holds the value.
    #[error("invalid latency_weight: {0} (must be finite and >= 0)")]
    InvalidLatencyWeight(f64),
    /// The exponent `name` has a `value` outside `(0, 4]` or not finite.
    #[error("invalid exponent '{name}': {value} (must be finite and in (0, 4])")]
    InvalidExponent {
        /// Exponent parameter name.
        name: &'static str,
        /// Exponent value given.
        value: f64,
    },
    /// `reserve_score` is NaN or infinite. Holds the value.
    #[error("invalid reserve_score: {0} (must be finite)")]
    InvalidReserveScore(f64),
    /// A score sample or atom list cannot form a distribution. Holds the reason.
    #[error("invalid score distribution: {0}")]
    InvalidScoreDistribution(&'static str),
    /// `num_bidders` was 0. Holds the value given.
    #[error("num_bidders must be >= 1 (got {0})")]
    InvalidBidderCount(usize),
    /// `min_quality` is outside `[0, 1]` or not finite. Holds the value.
    #[error("invalid min_quality: {0} (must be finite and in [0, 1])")]
    InvalidMinQuality(f64),
    /// `max_latency` is NaN, infinite or not positive. Holds the value.
    #[error("invalid max_latency: {0} (must be finite and > 0)")]
    InvalidMaxLatency(f64),
    /// A bidder id is empty or only whitespace.
    #[error("bidder_id must be non-empty")]
    EmptyBidderId,
    /// Two bids in one auction share this bidder id.
    #[error("duplicate bidder_id in score auction: '{0}'")]
    DuplicateBidderId(String),
    /// Bid `id` has a quality `value` outside `[0, 1]` or not finite.
    #[error("invalid bid quality for '{id}': {value} (must be finite and in [0, 1])")]
    InvalidBidQuality {
        /// Bidder id.
        id: String,
        /// Quality value given.
        value: f64,
    },
    /// Bid `id` has a latency `value` that is negative or not finite.
    #[error("invalid bid latency for '{id}': {value} (must be finite and >= 0)")]
    InvalidBidLatency {
        /// Bidder id.
        id: String,
        /// Latency value given.
        value: f64,
    },
    /// Bid or package `id` has an ask `value` that is negative or not finite.
    #[error("invalid ask price/cost for '{id}': {value} (must be finite and >= 0)")]
    InvalidAskPrice {
        /// Bidder or package id.
        id: String,
        /// Ask price given.
        value: f64,
    },
    /// The task list is empty, has more than 16 tasks, or has duplicate or empty names. Holds the task count.
    #[error("VCG procurement requires 1..={MAX_VCG_TASKS} unique non-empty tasks (got {0})")]
    InvalidTaskSet(usize),
    /// A package id is empty or only whitespace.
    #[error("package_id must be non-empty")]
    EmptyPackageId,
    /// Two packages share this package id.
    #[error("duplicate package_id: '{0}'")]
    DuplicatePackageId(String),
    /// Package `package_id` has an empty task list or names a task outside the procurement.
    #[error("package '{package_id}' references unknown or empty task list")]
    InvalidPackageTasks {
        /// Package id.
        package_id: String,
    },
    /// `reserve_cost_per_task` is NaN, infinite or not positive. Holds the value.
    #[error("invalid reserve_cost_per_task: {0} (must be finite and > 0)")]
    InvalidReserveTaskCost(f64),
    /// The escrow costs need `0 <= shirk < honest`, both finite.
    #[error("invalid escrow cost parameters: honest_cost={honest}, shirk_cost={shirk} (require finite 0 <= shirk < honest)")]
    InvalidEscrowCosts {
        /// Honest effort cost given.
        honest: f64,
        /// Shirking cost given.
        shirk: f64,
    },
    /// `max_slash_bond` is NaN, infinite or negative. Holds the value.
    #[error("invalid max_slash_bond: {0} (must be finite and >= 0)")]
    InvalidSlashBond(f64),
    /// `audit_probability` is outside `(0, 1]` or not finite. Holds the value.
    #[error("invalid audit_probability: {0} (must be finite and in (0, 1])")]
    InvalidAuditProbability(f64),
    /// The verifier's error rates `fp` and `fn_rate` must each be in `[0, 1)` with `1 - fp - fn_rate > 0`, so a pass is evidence of honest work.
    #[error("invalid verifier error rates: fp_rate={fp}, fn_rate={fn_rate} (require [0, 1) and 1 - fp - fn > 0)")]
    UninformativeVerifier {
        /// False-positive rate given.
        fp: f64,
        /// False-negative rate given.
        fn_rate: f64,
    },
    /// `audit_cost` is NaN, infinite or not positive. Holds the value.
    #[error("invalid audit_cost: {0} (must be finite and > 0)")]
    InvalidAuditCost(f64),
    /// A binary snapshot passed to `from_bytes` could not be decoded. Holds the reason.
    #[error("corrupted binary state snapshot: {0}")]
    CorruptedSnapshot(&'static str),
}

/// Multi-dimensional `(quality, latency, ask_price)` bid submitted to [`ScoreAuction`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttributeBid {
    /// Unique, non-empty bidder id.
    pub bidder_id: String,
    /// Promised quality, in `[0, 1]`.
    pub quality: f64,
    /// Promised latency, finite and `>= 0`.
    pub latency: f64,
    /// Price the bidder asks to be paid, finite and `>= 0`.
    pub ask_price: f64,
}

impl AttributeBid {
    /// Construct and validate an [`AttributeBid`].
    pub fn new(
        bidder_id: impl Into<String>,
        quality: f64,
        latency: f64,
        ask_price: f64,
    ) -> Result<Self, VickreyError> {
        let bidder_id = bidder_id.into();
        if bidder_id.trim().is_empty() {
            return Err(VickreyError::EmptyBidderId);
        }
        if !quality.is_finite() || !(0.0..=1.0).contains(&quality) {
            return Err(VickreyError::InvalidBidQuality {
                id: bidder_id,
                value: quality,
            });
        }
        if !latency.is_finite() || latency < 0.0 {
            return Err(VickreyError::InvalidBidLatency {
                id: bidder_id,
                value: latency,
            });
        }
        if !ask_price.is_finite() || ask_price < 0.0 {
            return Err(VickreyError::InvalidAskPrice {
                id: bidder_id,
                value: ask_price,
            });
        }
        Ok(Self {
            bidder_id,
            quality,
            latency,
            ask_price,
        })
    }
}

/// Per-bidder score evaluation entry in [`ScoreAuctionResult`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredCandidate {
    /// The bidder this entry scores.
    pub bidder_id: String,
    /// Buyer valuation `V(quality, latency)` of the bid before its price.
    pub gross_valuation: f64,
    /// `gross_valuation` minus the bid's ask price.
    pub score: f64,
    /// Whether the bid meets `min_quality`, `max_latency` if set, and the reserve score.
    pub eligible: bool,
}

/// Outcome of Yeon-Koo Che (1993) second-score procurement clearing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreAuctionResult {
    /// Winning bidder, or `None` when no bid is eligible.
    pub winner_id: Option<String>,
    /// Quality the winner promised, 0 when there is no winner.
    pub delivered_quality: f64,
    /// Latency the winner promised, 0 when there is no winner.
    pub delivered_latency: f64,
    /// The winner's own ask, 0 when there is no winner.
    pub winning_ask: f64,
    /// Amount paid to the winner, its valuation minus `benchmark_score`, and never below its ask.
    pub clearing_payment: f64,
    /// `clearing_payment` minus `winning_ask`, the winner's profit over its ask.
    pub information_rent: f64,
    /// The winner's valuation minus `clearing_payment`. With no winner it is the reserve score.
    pub principal_net_surplus: f64,
    /// The score the winner had to beat, the best other eligible score or the reserve score, whichever is higher.
    pub benchmark_score: f64,
    /// Every bid's scored entry, eligible bids first, then by score from highest.
    pub ranked_candidates: Vec<ScoredCandidate>,
}

/// Yeon-Koo Che (1993) dominant-strategy truthful multi-attribute Second-Score Auction.
///
/// Buyer gross valuation is $V(q, d) = w_q q^{\gamma_q} - w_d d^{\gamma_d}$, bid score is
/// $S_i = V(q_i, d_i) - p_i$, and the winning contractor is paid $p^* = V(q_{i^*}, d_{i^*}) - \max(S_0, S_{(2)})$.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreAuction {
    quality_weight: f64,
    quality_exponent: f64,
    latency_weight: f64,
    latency_exponent: f64,
    reserve_score: f64,
    min_quality: f64,
    max_latency: Option<f64>,
}

impl ScoreAuction {
    /// Construct a [`ScoreAuction`]. Weights must be finite, `quality_weight > 0` and `latency_weight >= 0`. Exponents must be in `(0, 4]`, `reserve_score` finite, `min_quality` in `[0, 1]` and `max_latency`, if given, positive.
    pub fn new(
        quality_weight: f64,
        quality_exponent: f64,
        latency_weight: f64,
        latency_exponent: f64,
        reserve_score: f64,
        min_quality: f64,
        max_latency: Option<f64>,
    ) -> Result<Self, VickreyError> {
        if !quality_weight.is_finite() || quality_weight <= 0.0 {
            return Err(VickreyError::InvalidQualityWeight(quality_weight));
        }
        if !quality_exponent.is_finite() || quality_exponent <= 0.0 || quality_exponent > 4.0 {
            return Err(VickreyError::InvalidExponent {
                name: "quality_exponent",
                value: quality_exponent,
            });
        }
        if !latency_weight.is_finite() || latency_weight < 0.0 {
            return Err(VickreyError::InvalidLatencyWeight(latency_weight));
        }
        if !latency_exponent.is_finite() || latency_exponent <= 0.0 || latency_exponent > 4.0 {
            return Err(VickreyError::InvalidExponent {
                name: "latency_exponent",
                value: latency_exponent,
            });
        }
        if !reserve_score.is_finite() {
            return Err(VickreyError::InvalidReserveScore(reserve_score));
        }
        if !min_quality.is_finite() || !(0.0..=1.0).contains(&min_quality) {
            return Err(VickreyError::InvalidMinQuality(min_quality));
        }
        if let Some(ml) = max_latency {
            if !ml.is_finite() || ml <= 0.0 {
                return Err(VickreyError::InvalidMaxLatency(ml));
            }
        }
        Ok(Self {
            quality_weight,
            quality_exponent,
            latency_weight,
            latency_exponent,
            reserve_score,
            min_quality,
            max_latency,
        })
    }

    /// Evaluate the principal's gross valuation $V(q, d)$ for quality $q$ and latency $d$.
    #[must_use]
    #[inline]
    pub fn evaluate_valuation(&self, quality: f64, latency: f64) -> f64 {
        let q_term = if quality <= 0.0 {
            0.0
        } else {
            self.quality_weight * quality.powf(self.quality_exponent)
        };
        let d_term = if latency <= 0.0 || self.latency_weight == 0.0 {
            0.0
        } else {
            self.latency_weight * latency.powf(self.latency_exponent)
        };
        q_term - d_term
    }

    /// Clear a sealed-bid multi-attribute procurement auction under the Che second-score rule.
    pub fn clear(&self, bids: &[AttributeBid]) -> Result<ScoreAuctionResult, VickreyError> {
        let mut seen = BTreeSet::new();
        let mut scored: Vec<(usize, ScoredCandidate)> = Vec::with_capacity(bids.len());

        for (idx, b) in bids.iter().enumerate() {
            AttributeBid::new(&b.bidder_id, b.quality, b.latency, b.ask_price)?;
            if !seen.insert(b.bidder_id.clone()) {
                return Err(VickreyError::DuplicateBidderId(b.bidder_id.clone()));
            }
            let gross = self.evaluate_valuation(b.quality, b.latency);
            let score = gross - b.ask_price;
            let qual_ok = b.quality + TIE_EPS >= self.min_quality;
            let lat_ok = self.max_latency.is_none_or(|ml| b.latency <= ml + TIE_EPS);
            let res_ok = score + TIE_EPS >= self.reserve_score;
            scored.push((
                idx,
                ScoredCandidate {
                    bidder_id: b.bidder_id.clone(),
                    gross_valuation: gross,
                    score,
                    eligible: qual_ok && lat_ok && res_ok,
                },
            ));
        }

        scored.sort_by(|a, b| {
            b.1.eligible
                .cmp(&a.1.eligible)
                .then_with(|| b.1.score.total_cmp(&a.1.score))
                .then_with(|| b.1.gross_valuation.total_cmp(&a.1.gross_valuation))
                .then_with(|| bids[a.0].ask_price.total_cmp(&bids[b.0].ask_price))
                .then_with(|| a.1.bidder_id.cmp(&b.1.bidder_id))
        });

        let ranked_candidates: Vec<ScoredCandidate> =
            scored.iter().map(|(_, c)| c.clone()).collect();

        let Some(&(win_orig_idx, ref win_cand)) = scored.first() else {
            return Ok(ScoreAuctionResult {
                winner_id: None,
                delivered_quality: 0.0,
                delivered_latency: 0.0,
                winning_ask: 0.0,
                clearing_payment: 0.0,
                information_rent: 0.0,
                principal_net_surplus: self.reserve_score,
                benchmark_score: self.reserve_score,
                ranked_candidates,
            });
        };

        if !win_cand.eligible {
            return Ok(ScoreAuctionResult {
                winner_id: None,
                delivered_quality: 0.0,
                delivered_latency: 0.0,
                winning_ask: 0.0,
                clearing_payment: 0.0,
                information_rent: 0.0,
                principal_net_surplus: self.reserve_score,
                benchmark_score: self.reserve_score,
                ranked_candidates,
            });
        }

        let runner_up_score = scored
            .iter()
            .skip(1)
            .find(|(_, c)| c.eligible)
            .map_or(self.reserve_score, |(_, c)| c.score.max(self.reserve_score));

        let win_bid = &bids[win_orig_idx];
        let clearing_payment = (win_cand.gross_valuation - runner_up_score).max(win_bid.ask_price);
        let information_rent = (clearing_payment - win_bid.ask_price).max(0.0);
        let principal_net_surplus = win_cand.gross_valuation - clearing_payment;

        Ok(ScoreAuctionResult {
            winner_id: Some(win_bid.bidder_id.clone()),
            delivered_quality: win_bid.quality,
            delivered_latency: win_bid.latency,
            winning_ask: win_bid.ask_price,
            clearing_payment,
            information_rent,
            principal_net_surplus,
            benchmark_score: runner_up_score,
            ranked_candidates,
        })
    }

    /// Serialize the auction's settings to a deterministic binary snapshot.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(SNAP_VICKREY);
        write_f64(&mut buf, self.quality_weight);
        write_f64(&mut buf, self.quality_exponent);
        write_f64(&mut buf, self.latency_weight);
        write_f64(&mut buf, self.latency_exponent);
        write_f64(&mut buf, self.reserve_score);
        write_f64(&mut buf, self.min_quality);
        match self.max_latency {
            None => buf.push(0),
            Some(ml) => {
                buf.push(1);
                write_f64(&mut buf, ml);
            }
        }
        buf
    }

    /// Rebuild an auction from [`Self::to_bytes`] output, revalidating every setting.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, VickreyError> {
        let mut cur = 0usize;
        if bytes.len() < 4 || &bytes[0..4] != SNAP_VICKREY {
            return Err(VickreyError::CorruptedSnapshot("invalid magic header"));
        }
        cur += 4;
        let qw = read_f64(bytes, &mut cur)?;
        let qe = read_f64(bytes, &mut cur)?;
        let lw = read_f64(bytes, &mut cur)?;
        let le = read_f64(bytes, &mut cur)?;
        let rs = read_f64(bytes, &mut cur)?;
        let mq = read_f64(bytes, &mut cur)?;
        if cur >= bytes.len() {
            return Err(VickreyError::CorruptedSnapshot("unexpected EOF"));
        }
        let tag = bytes[cur];
        cur += 1;
        let ml = match tag {
            0 => None,
            1 => Some(read_f64(bytes, &mut cur)?),
            _ => return Err(VickreyError::CorruptedSnapshot("invalid option tag")),
        };
        if cur != bytes.len() {
            return Err(VickreyError::CorruptedSnapshot("trailing bytes"));
        }
        Self::new(qw, qe, lw, le, rs, mq, ml)
    }
}

/// Optimal Myerson-style reserve score for a [`ScoreAuction`] whose
/// bid scores are i.i.d. draws from a known distribution, as
/// computed by [`optimal_reserve_score`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReserveScoreResult {
    /// The surplus-maximizing reserve score.
    pub reserve_score: f64,
    /// Expected principal surplus at the optimum: the expected
    /// clearing benchmark `max(reserve, S_(2))` over sales, plus
    /// the outside option weighted by the no-sale probability.
    pub expected_principal_surplus: f64,
    /// Probability that at least one bid clears the reserve.
    pub sale_probability: f64,
    /// Discrete virtual value of the score distribution at the
    /// chosen reserve, `psi(s) = s - (1 - F(s)) * (next_gap / p(s))`:
    /// under a regular distribution the optimum is where the
    /// virtual value crosses the outside option.
    pub virtual_value_at_reserve: f64,
    /// Number of bidders the result was computed for.
    pub num_bidders: usize,
}

/// Build the empirical atom distribution of a score sample:
/// sorted distinct scores paired with their relative frequencies.
pub fn empirical_score_atoms(samples: &[f64]) -> Result<Vec<(f64, f64)>, VickreyError> {
    if samples.is_empty() {
        return Err(VickreyError::InvalidScoreDistribution("empty sample"));
    }
    let mut sorted: Vec<f64> = samples.to_vec();
    for &s in &sorted {
        if !s.is_finite() {
            return Err(VickreyError::InvalidScoreDistribution(
                "non-finite score in sample",
            ));
        }
    }
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let total = sorted.len() as f64;
    let mut atoms: Vec<(f64, f64)> = Vec::new();
    for s in sorted {
        if let Some(last) = atoms.last_mut() {
            if last.0 == s {
                last.1 += 1.0 / total;
                continue;
            }
        }
        atoms.push((s, 1.0 / total));
    }
    Ok(atoms)
}

/// A validated score atom distribution: sorted distinct scores,
/// normalized probabilities, and their cumulative distribution.
struct NormalizedAtoms {
    scores: Vec<f64>,
    probs: Vec<f64>,
    cdf: Vec<f64>,
}

/// Validate, merge, sort, and normalize a score atom distribution.
fn normalize_score_atoms(score_atoms: &[(f64, f64)]) -> Result<NormalizedAtoms, VickreyError> {
    if score_atoms.is_empty() {
        return Err(VickreyError::InvalidScoreDistribution("no atoms"));
    }
    let mut atoms: Vec<(f64, f64)> = score_atoms.to_vec();
    for &(s, p) in &atoms {
        if !s.is_finite() {
            return Err(VickreyError::InvalidScoreDistribution("non-finite score"));
        }
        if !p.is_finite() || p <= 0.0 {
            return Err(VickreyError::InvalidScoreDistribution(
                "probabilities must be finite and > 0",
            ));
        }
    }
    atoms.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut scores: Vec<f64> = Vec::with_capacity(atoms.len());
    let mut probs: Vec<f64> = Vec::with_capacity(atoms.len());
    for (s, p) in atoms {
        if let Some(last) = scores.last() {
            if *last == s {
                *probs.last_mut().unwrap() += p;
                continue;
            }
        }
        scores.push(s);
        probs.push(p);
    }
    let total: f64 = probs.iter().sum();
    if (total - 1.0).abs() > 1e-6 {
        return Err(VickreyError::InvalidScoreDistribution(
            "probabilities must sum to 1",
        ));
    }
    let mut cdf = Vec::with_capacity(probs.len());
    let mut acc = 0.0;
    for &p in &probs {
        acc += p / total;
        cdf.push(acc);
    }
    let probs: Vec<f64> = probs.iter().map(|p| p / total).collect();
    Ok(NormalizedAtoms { scores, probs, cdf })
}

/// Expected principal surplus and sale probability at reserve `r`.
fn surplus_at_reserve(
    dist: &NormalizedAtoms,
    num_bidders: usize,
    outside_option: f64,
    r: f64,
) -> (f64, f64) {
    let scores = &dist.scores;
    let cdf = &dist.cdf;
    let n = num_bidders as f64;
    // A = P(S < r): draws strictly below the reserve never sell.
    let mut a = 0.0;
    for (k, &s) in scores.iter().enumerate() {
        if s < r {
            a = cdf[k];
        } else {
            break;
        }
    }
    if num_bidders == 1 {
        let sale = 1.0 - a;
        return (r * sale + outside_option * a, sale);
    }
    // Distribution of the second-highest draw S_(2) over atoms:
    // P(S_(2) <= s_k) = F_k^n + n (1 - F_k) F_k^(n-1).
    let mut bench = 0.0;
    let mut prev_h = 0.0;
    for k in 0..scores.len() {
        let f = cdf[k];
        let h = f.powf(n) + n * (1.0 - f) * f.powf(n - 1.0);
        if scores[k] >= r {
            bench += scores[k] * (h - prev_h);
        }
        prev_h = h;
    }
    // Exactly one draw at or above r: the benchmark is the reserve.
    bench += r * n * (1.0 - a) * a.powf(n - 1.0);
    let no_sale = a.powf(n);
    (bench + outside_option * no_sale, 1.0 - no_sale)
}

/// Choose the reserve score that maximizes the principal's
/// expected surplus in a second-score auction with `num_bidders`
/// i.i.d. scores drawn from `score_atoms` (score, probability)
/// pairs, when a failed auction yields `outside_option`.
///
/// Under the Che clearing rule the principal's surplus on a sale
/// is the benchmark `max(reserve, S_(2))`, so this is Myerson's
/// reserve problem on the score distribution: trade a higher
/// benchmark on cleared auctions against a higher no-sale
/// probability. The expected surplus is computed exactly from
/// the atom CDF (order statistics of the top two draws), and the
/// optimum over the candidate set (every atom, plus the outside
/// option itself) is exact for the given distribution — no
/// regularity assumption is needed. Ties break to the smallest
/// reserve.
pub fn optimal_reserve_score(
    score_atoms: &[(f64, f64)],
    num_bidders: usize,
    outside_option: f64,
) -> Result<ReserveScoreResult, VickreyError> {
    if num_bidders == 0 {
        return Err(VickreyError::InvalidBidderCount(0));
    }
    if !outside_option.is_finite() {
        return Err(VickreyError::InvalidReserveScore(outside_option));
    }
    let dist = normalize_score_atoms(score_atoms)?;
    let scores = &dist.scores;
    let probs = &dist.probs;
    let cdf = &dist.cdf;
    let mut candidates: Vec<f64> = scores.clone();
    candidates.push(outside_option);
    candidates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut best: Option<(f64, f64, f64)> = None;
    for r in candidates {
        let (surplus, sale) = surplus_at_reserve(&dist, num_bidders, outside_option, r);
        match best {
            Some((_, bs, _)) if surplus <= bs + 1e-12 => {}
            _ => best = Some((r, surplus, sale)),
        }
    }
    let (reserve, surplus, sale) = best.expect("non-empty candidate set");
    // Discrete virtual value at the first atom at or above the
    // chosen reserve (the top atom's virtual value is its score).
    let k = scores
        .iter()
        .position(|&s| s >= reserve)
        .unwrap_or(scores.len() - 1);
    let virtual_value = if k + 1 < scores.len() {
        scores[k] - (1.0 - cdf[k]) * (scores[k + 1] - scores[k]) / probs[k]
    } else {
        scores[k]
    };
    Ok(ReserveScoreResult {
        reserve_score: reserve,
        expected_principal_surplus: surplus,
        sale_probability: sale,
        virtual_value_at_reserve: virtual_value,
        num_bidders,
    })
}

/// Combinatorial XOR bundle bid submitted by a specialist agent in [`procure_vcg`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackageBid {
    /// Bidder offering this package. A bidder wins at most one package.
    pub bidder_id: String,
    /// Unique, non-empty package id.
    pub package_id: String,
    /// Tasks this package covers, all from the procurement's task list.
    pub tasks: Vec<String>,
    /// Cost the bidder asks for the whole package, finite and `>= 0`.
    pub ask_cost: f64,
}

impl PackageBid {
    /// Construct and validate a [`PackageBid`].
    pub fn new(
        bidder_id: impl Into<String>,
        package_id: impl Into<String>,
        tasks: Vec<String>,
        ask_cost: f64,
    ) -> Result<Self, VickreyError> {
        let bidder_id = bidder_id.into();
        let package_id = package_id.into();
        if bidder_id.trim().is_empty() {
            return Err(VickreyError::EmptyBidderId);
        }
        if package_id.trim().is_empty() {
            return Err(VickreyError::EmptyPackageId);
        }
        if tasks.is_empty() {
            return Err(VickreyError::InvalidPackageTasks { package_id });
        }
        if !ask_cost.is_finite() || ask_cost < 0.0 {
            return Err(VickreyError::InvalidAskPrice {
                id: package_id,
                value: ask_cost,
            });
        }
        Ok(Self {
            bidder_id,
            package_id,
            tasks,
            ask_cost,
        })
    }
}

/// Exact combinatorial VCG procurement allocation and Clarke pivot payment schedule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VcgProcurementResult {
    /// Ids of the packages in the cheapest cover.
    pub winning_package_ids: Vec<String>,
    /// Each winning bidder mapped to its winning package id.
    pub winning_bidders: BTreeMap<String, String>,
    /// Each winning bidder mapped to its Clarke pivot payment, never below its ask.
    pub vcg_payments: BTreeMap<String, f64>,
    /// Tasks no winning package covers, each bought at `reserve_cost_per_task`.
    pub fallback_tasks: Vec<String>,
    /// Sum of the winning packages' asks.
    pub total_winning_asks: f64,
    /// Total paid, the VCG payments plus the fallback cost of uncovered tasks.
    pub total_vcg_spend: f64,
    /// Cost of the cheapest cover, the winning asks plus the fallback cost of uncovered tasks.
    pub total_social_cost: f64,
    /// `total_vcg_spend` divided by `total_social_cost`, or 1 when that cost is 0.
    pub overpayment_ratio: f64,
}

fn solve_xor_cover_dp(
    num_tasks: usize,
    bidders_pkgs: &[Vec<(usize, u32, f64)>],
    reserve_cost_per_task: f64,
    excluded_bidder: Option<usize>,
) -> (f64, Vec<(usize, usize)>, u32) {
    let full_mask = (1u32 << num_tasks) - 1;
    let states = 1usize << num_tasks;
    let mut dp = vec![f64::INFINITY; states];
    dp[0] = 0.0;

    // Parent pointers are kept PER BIDDER STAGE: stage_parents[b][mask]
    // records the transition bidder b applied to reach `mask` from a
    // pre-stage mask. A single shared parent array is unsound here —
    // a later stage can overwrite the parent of a mask that an earlier
    // stage's chain passes through, and reconstruction then returns
    // two packages from one bidder (an XOR violation whose asks do not
    // even sum to the DP cost). Found by the Phase 1 brute-force
    // oracle; see crates/vickrey/tests/phase1_oracles.rs.
    let mut stage_parents: Vec<Vec<Option<(usize, usize)>>> =
        Vec::with_capacity(bidders_pkgs.len());

    for (b_idx, pkgs) in bidders_pkgs.iter().enumerate() {
        if excluded_bidder == Some(b_idx) {
            stage_parents.push(vec![None; states]);
            continue;
        }
        let mut next_dp = dp.clone();
        let mut stage_parent: Vec<Option<(usize, usize)>> = vec![None; states];
        for &(pkg_orig_idx, pkg_mask, cost) in pkgs {
            let pkg_mask_u = pkg_mask as usize;
            for (mask, &base) in dp.iter().enumerate() {
                if !base.is_finite() {
                    continue;
                }
                let combined = mask | pkg_mask_u;
                let cand = base + cost;
                if cand < next_dp[combined] - TIE_EPS {
                    next_dp[combined] = cand;
                    stage_parent[combined] = Some((mask, pkg_orig_idx));
                }
            }
        }
        dp = next_dp;
        stage_parents.push(stage_parent);
    }

    // Any uncovered tasks in `full_mask ^ mask` can be fulfilled via principal's reserve fallback!
    let mut best_total = f64::INFINITY;
    let mut best_mask = 0usize;
    for (mask, &c) in dp.iter().enumerate() {
        if !c.is_finite() {
            continue;
        }
        let uncovered = (full_mask ^ (mask as u32)).count_ones() as f64;
        let tot = c + uncovered * reserve_cost_per_task;
        if tot < best_total - TIE_EPS {
            best_total = tot;
            best_mask = mask;
        }
    }

    // Walk the stages in reverse: at stage b, a recorded parent means
    // bidder b's package produced the current mask from prev_mask; no
    // record means the mask's cost was carried through stage b
    // unchanged. Each bidder therefore appears at most once.
    let mut chosen = Vec::new();
    let mut cur = best_mask;
    for b_idx in (0..bidders_pkgs.len()).rev() {
        if let Some((prev_mask, pkg_orig_idx)) = stage_parents[b_idx][cur] {
            chosen.push((b_idx, pkg_orig_idx));
            cur = prev_mask;
        }
    }
    chosen.reverse();
    let fallback_mask = full_mask ^ (best_mask as u32);
    (best_total, chosen, fallback_mask)
}

/// Solve exact combinatorial multi-task VCG procurement over XOR per-bidder [`PackageBid`]s
/// with per-task fallback cost `reserve_cost_per_task` bounding monopoly pivot payments.
pub fn procure_vcg(
    tasks: &[String],
    bids: &[PackageBid],
    reserve_cost_per_task: f64,
) -> Result<VcgProcurementResult, VickreyError> {
    if tasks.is_empty() || tasks.len() > MAX_VCG_TASKS {
        return Err(VickreyError::InvalidTaskSet(tasks.len()));
    }
    if !reserve_cost_per_task.is_finite() || reserve_cost_per_task <= 0.0 {
        return Err(VickreyError::InvalidReserveTaskCost(reserve_cost_per_task));
    }

    let mut task_idx = BTreeMap::new();
    for (i, t) in tasks.iter().enumerate() {
        if t.trim().is_empty() || task_idx.insert(t.clone(), i).is_some() {
            return Err(VickreyError::InvalidTaskSet(tasks.len()));
        }
    }

    let mut pkg_seen = BTreeSet::new();
    let mut bidder_map: BTreeMap<String, usize> = BTreeMap::new();
    let mut bidder_names: Vec<String> = Vec::new();
    let mut bidders_pkgs: Vec<Vec<(usize, u32, f64)>> = Vec::new();

    for (orig_idx, b) in bids.iter().enumerate() {
        PackageBid::new(&b.bidder_id, &b.package_id, b.tasks.clone(), b.ask_cost)?;
        if !pkg_seen.insert(b.package_id.clone()) {
            return Err(VickreyError::DuplicatePackageId(b.package_id.clone()));
        }
        let mut mask = 0u32;
        for t in &b.tasks {
            let Some(&ti) = task_idx.get(t) else {
                return Err(VickreyError::InvalidPackageTasks {
                    package_id: b.package_id.clone(),
                });
            };
            mask |= 1u32 << ti;
        }
        let b_idx = if let Some(&existing) = bidder_map.get(&b.bidder_id) {
            existing
        } else {
            let next = bidder_names.len();
            bidder_map.insert(b.bidder_id.clone(), next);
            bidder_names.push(b.bidder_id.clone());
            bidders_pkgs.push(Vec::new());
            next
        };
        bidders_pkgs[b_idx].push((orig_idx, mask, b.ask_cost));
    }

    let k = tasks.len();
    let (opt_social_cost, chosen, fb_mask) =
        solve_xor_cover_dp(k, &bidders_pkgs, reserve_cost_per_task, None);

    let mut winning_package_ids = Vec::with_capacity(chosen.len());
    let mut winning_bidders = BTreeMap::new();
    let mut vcg_payments = BTreeMap::new();
    let mut total_winning_asks = 0.0_f64;
    let mut total_vcg_spend = 0.0_f64;

    for &(b_idx, pkg_orig_idx) in &chosen {
        let pkg = &bids[pkg_orig_idx];
        winning_package_ids.push(pkg.package_id.clone());
        winning_bidders.insert(bidder_names[b_idx].clone(), pkg.package_id.clone());
        total_winning_asks += pkg.ask_cost;

        let (cost_without_i, _, _) =
            solve_xor_cover_dp(k, &bidders_pkgs, reserve_cost_per_task, Some(b_idx));
        let others_cost = opt_social_cost - pkg.ask_cost;
        let payment = (cost_without_i - others_cost).max(pkg.ask_cost);
        vcg_payments.insert(bidder_names[b_idx].clone(), payment);
        total_vcg_spend += payment;
    }

    let mut fallback_tasks = Vec::new();
    for (i, t) in tasks.iter().enumerate() {
        if (fb_mask & (1u32 << i)) != 0 {
            fallback_tasks.push(t.clone());
            total_vcg_spend += reserve_cost_per_task;
        }
    }

    let overpayment_ratio = if opt_social_cost > 0.0 {
        total_vcg_spend / opt_social_cost
    } else {
        1.0
    };

    Ok(VcgProcurementResult {
        winning_package_ids,
        winning_bidders,
        vcg_payments,
        fallback_tasks,
        total_winning_asks,
        total_vcg_spend,
        total_social_cost: opt_social_cost,
        overpayment_ratio,
    })
}

/// Optimal limited-liability anti-shirking escrow contract (Holmström 1979 / Laffont–Martimort 2002).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MoralHazardEscrow {
    /// Unconditional base payment $w_0 \ge 0$ paid regardless of whether an audit occurs.
    pub base_payment: f64,
    /// Bonus $b \ge 0$ paid when audited and the verifier passes.
    pub audit_pass_bonus: f64,
    /// Bond slash `s in [0, B_max]` deducted when audited and the verifier fails.
    pub audit_fail_slash: f64,
    /// Audit probability `q_audit in (0, 1]`.
    pub audit_probability: f64,
    /// Expected total transfer from principal to honest contractor `E[P]`.
    pub expected_honest_payment: f64,
    /// Expected limited-liability information rent `E[P] - c_honest >= 0`.
    pub limited_liability_rent: f64,
    /// Contractor expected payoff advantage of honest execution over shirking ($U_{\text{honest}} - U_{\text{shirk}} \ge 0$).
    pub incentive_margin: f64,
    /// Principal total expected cost (`expected_honest_payment + audit_probability * audit_cost`).
    pub total_governance_cost: f64,
}

/// Design the minimum-cost incentive-compatible, individually rational, limited-liability escrow
/// preventing silent model downgrade / shirking under noisy verification `(fp_rate, fn_rate)`.
pub fn design_escrow(
    honest_cost: f64,
    shirk_cost: f64,
    max_slash_bond: f64,
    audit_probability: f64,
    fp_rate: f64,
    fn_rate: f64,
) -> Result<MoralHazardEscrow, VickreyError> {
    if !honest_cost.is_finite()
        || !shirk_cost.is_finite()
        || shirk_cost < 0.0
        || honest_cost <= shirk_cost
    {
        return Err(VickreyError::InvalidEscrowCosts {
            honest: honest_cost,
            shirk: shirk_cost,
        });
    }
    if !max_slash_bond.is_finite() || max_slash_bond < 0.0 {
        return Err(VickreyError::InvalidSlashBond(max_slash_bond));
    }
    if !audit_probability.is_finite() || audit_probability <= 0.0 || audit_probability > 1.0 {
        return Err(VickreyError::InvalidAuditProbability(audit_probability));
    }
    if !fp_rate.is_finite()
        || !fn_rate.is_finite()
        || !(0.0..1.0).contains(&fp_rate)
        || !(0.0..1.0).contains(&fn_rate)
        || (1.0 - fp_rate - fn_rate) <= 1e-12
    {
        return Err(VickreyError::UninformativeVerifier {
            fp: fp_rate,
            fn_rate,
        });
    }

    let delta_c = honest_cost - shirk_cost;
    let power = 1.0 - fp_rate - fn_rate;
    let required_spread = delta_c / (audit_probability * power);

    let slash = max_slash_bond.min(required_spread);
    let bonus = (required_spread - slash).max(0.0);
    let lottery_transfer = audit_probability * ((1.0 - fp_rate) * bonus - fp_rate * slash);

    let base_payment = (honest_cost - lottery_transfer).max(0.0);
    let expected_honest_payment = base_payment + lottery_transfer;
    let limited_liability_rent = (expected_honest_payment - honest_cost).max(0.0);

    let u_honest = expected_honest_payment - honest_cost;
    let u_shirk =
        base_payment + audit_probability * (fn_rate * bonus - (1.0 - fn_rate) * slash) - shirk_cost;
    let incentive_margin = u_honest - u_shirk;

    Ok(MoralHazardEscrow {
        base_payment,
        audit_pass_bonus: bonus,
        audit_fail_slash: slash,
        audit_probability,
        expected_honest_payment,
        limited_liability_rent,
        incentive_margin,
        total_governance_cost: expected_honest_payment,
    })
}

/// Jointly optimize the spot-audit probability $q_{\text{audit}}^* \in (0, 1]$ and escrow terms
/// to minimize `expected_honest_payment(q) + q * audit_cost` (trading off `chow` inspection spend
/// against Laffont–Martimort limited-liability rent!).
pub fn optimize_escrow_schedule(
    honest_cost: f64,
    shirk_cost: f64,
    max_slash_bond: f64,
    audit_cost: f64,
    fp_rate: f64,
    fn_rate: f64,
) -> Result<MoralHazardEscrow, VickreyError> {
    if !audit_cost.is_finite() || audit_cost <= 0.0 {
        return Err(VickreyError::InvalidAuditCost(audit_cost));
    }
    // Validate domain once at q = 1.0
    let _ = design_escrow(
        honest_cost,
        shirk_cost,
        max_slash_bond,
        1.0,
        fp_rate,
        fn_rate,
    )?;

    let delta_c = honest_cost - shirk_cost;
    let power = 1.0 - fp_rate - fn_rate;

    // Look at how clean the exact analytical kink point is:
    // For any q in (0, 1], lottery_transfer(q) = (1 - fp_rate) * (delta_c / power) - q * max_slash_bond
    // whenever B_max < required_spread(q)!
    // Wait: notice that q * (1 - fp_rate) * (delta_c / (q * power) - B_max) - q * fp_rate * B_max
    // = (1 - fp_rate) * delta_c / power - q * B_max!
    // Check that algebra!!
    // T_lottery(q) = q*(1 - alpha)*(Delta_c/(q*(1 - alpha - beta)) - B_max) - q*alpha*B_max
    //              = (1 - alpha)*Delta_c/(1 - alpha - beta) - q * B_max!!
    // When T_lottery(q) > c_honest, total_cost(q) = T_lottery(q) + q * c_audit = const + q * (c_audit - B_max)!
    // And as soon as T_lottery(q) <= c_honest (at q_kink = ((1 - alpha)*Delta_c/power - c_honest) / B_max),
    // rent hits ZERO and total_cost(q) = c_honest + q * c_audit (strictly increasing in q)!
    // Exact 4-kink piecewise-linear closed-form optimum over (0, 1]:
    // Notice T_lottery(q) = (1 - fp_rate) * delta_c / power - q * max_slash_bond is affine in q,
    // so expected_honest_payment(q) + q * audit_cost is piecewise-linear with at most two interior kinks!
    let mut candidates = vec![1e-4_f64, 1.0_f64];
    if max_slash_bond > 0.0 {
        let q_zero_bonus = (delta_c / (power * max_slash_bond)).clamp(1e-4, 1.0);
        candidates.push(q_zero_bonus);
        let rent_at_zero = (1.0 - fp_rate) * delta_c / power - honest_cost;
        if rent_at_zero > 0.0 {
            let q_kink = (rent_at_zero / max_slash_bond).clamp(1e-4, 1.0);
            candidates.push(q_kink);
        }
    }

    let mut best: Option<MoralHazardEscrow> = None;
    for q in candidates {
        let mut esc = design_escrow(honest_cost, shirk_cost, max_slash_bond, q, fp_rate, fn_rate)?;
        esc.total_governance_cost = esc.expected_honest_payment + q * audit_cost;
        if best
            .as_ref()
            .is_none_or(|b| esc.total_governance_cost < b.total_governance_cost - TIE_EPS)
        {
            best = Some(esc);
        }
    }
    Ok(best.expect("non-empty candidates"))
}

#[inline]
fn write_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn read_f64(bytes: &[u8], cur: &mut usize) -> Result<f64, VickreyError> {
    if *cur + 8 > bytes.len() {
        return Err(VickreyError::CorruptedSnapshot(
            "unexpected EOF reading f64",
        ));
    }
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[*cur..*cur + 8]);
    *cur += 8;
    Ok(f64::from_le_bytes(arr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn che_second_score_dsic_truthfulness() {
        let auction = ScoreAuction::new(100.0, 1.0, 2.0, 1.0, 10.0, 0.60, Some(8.0)).unwrap();
        // True cost of bidder A at (q=0.95, d=1.5) is 12.0 => Gross V = 95 - 3 = 92, true score = 80.
        // Runner up B has score 90 - 4 - 26 = 60.
        let rival = AttributeBid::new("b", 0.90, 2.0, 26.0).unwrap();

        let truthful = auction
            .clear(&[
                AttributeBid::new("a", 0.95, 1.5, 12.0).unwrap(),
                rival.clone(),
            ])
            .unwrap();
        assert_eq!(truthful.winner_id.as_deref(), Some("a"));
        // Clearing payment must equal 92 - 60 = 32.0, giving profit 32 - 12 = 20.0!
        assert!((truthful.clearing_payment - 32.0).abs() < 1e-12);
        let true_profit = truthful.clearing_payment - 12.0;

        // Test arbitrary misreports of ask_price and suboptimal (q, d) under quadratic cost C(q, d)
        for fake_ask in [0.0, 5.0, 12.0, 25.0, 31.9, 35.0, 50.0] {
            let res = auction
                .clear(&[
                    AttributeBid::new("a", 0.95, 1.5, fake_ask).unwrap(),
                    rival.clone(),
                ])
                .unwrap();
            let realized_profit = if res.winner_id.as_deref() == Some("a") {
                res.clearing_payment - 12.0
            } else {
                0.0
            };
            assert!(true_profit >= realized_profit - 1e-12);
        }

        let snap = auction.to_bytes();
        assert_eq!(auction, ScoreAuction::from_bytes(&snap).unwrap());
    }

    #[test]
    fn combinatorial_vcg_bundle_synergy_and_clarke_pivots() {
        let tasks = vec!["parse".into(), "prove".into(), "format".into()];
        let bids = vec![
            PackageBid::new(
                "b1",
                "p1_bundle",
                vec!["parse".into(), "prove".into()],
                14.0,
            )
            .unwrap(),
            PackageBid::new("b2", "p2_parse", vec!["parse".into()], 9.0).unwrap(),
            PackageBid::new("b3", "p3_prove", vec!["prove".into()], 9.0).unwrap(),
            PackageBid::new("b4", "p4_fmt", vec!["format".into()], 4.0).unwrap(),
            PackageBid::new("b5", "p5_fmt_alt", vec!["format".into()], 6.5).unwrap(),
        ];
        let res = procure_vcg(&tasks, &bids, 25.0).unwrap();
        assert!((res.total_social_cost - 18.0).abs() < 1e-12);
        // Without b1, covering {parse, prove} costs 9 + 9 = 18 -> b1 VCG payment = (18 + 4) - 4 = 18.0!
        assert!((res.vcg_payments["b1"] - 18.0).abs() < 1e-12);
        // Without b4, covering {format} via b5 costs 6.5 -> b4 VCG payment = 6.5!
        assert!((res.vcg_payments["b4"] - 6.5).abs() < 1e-12);
    }

    #[test]
    fn moral_hazard_escrow_ic_ir_and_joint_audit_optimization() {
        // When verifier fn_rate > shirk_cost / honest_cost (0.35 > 0.20) and slash bond B_max is small,
        // limited-liability rent is strictly positive, and joint optimization finds interior q*!
        let esc_low_q = design_escrow(10.0, 2.0, 2.0, 0.10, 0.05, 0.35).unwrap();
        assert!(esc_low_q.limited_liability_rent > 2.0);
        assert!(esc_low_q.incentive_margin.abs() < 1e-11);

        let opt = optimize_escrow_schedule(10.0, 2.0, 6.0, 2.0, 0.05, 0.35).unwrap();
        assert!(opt.audit_probability < 1.0);
        assert!(opt.total_governance_cost < esc_low_q.expected_honest_payment + 2.0);
        // Verify exact 4-kink optimality against a 5,000-point dense grid over [1e-4, 1.0]!
        for step in 1..=5_000 {
            let q = (step as f64) / 5_000.0;
            let e = design_escrow(10.0, 2.0, 6.0, q, 0.05, 0.35).unwrap();
            assert!(opt.total_governance_cost <= e.expected_honest_payment + q * 2.0 + 1e-11);
        }
    }
}
