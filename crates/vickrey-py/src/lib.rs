#![warn(missing_docs)]
//! Python bindings for `vickrey` second-score auctions, Myerson reserves, VCG procurement, and escrows.

use std::collections::BTreeMap;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyTuple};

use ::vickrey as core;

fn to_py_err(err: core::VickreyError) -> PyErr {
    PyValueError::new_err(err.to_string())
}

/// Multi-attribute `(quality, latency, ask_price)` bid for `ScoreAuction`.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct AttributeBid {
    pub(crate) inner: core::AttributeBid,
}

#[pymethods]
impl AttributeBid {
    #[new]
    fn new(bidder_id: String, quality: f64, latency: f64, ask_price: f64) -> PyResult<Self> {
        let inner =
            core::AttributeBid::new(bidder_id, quality, latency, ask_price).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn bidder_id(&self) -> &str {
        &self.inner.bidder_id
    }

    #[getter]
    fn quality(&self) -> f64 {
        self.inner.quality
    }

    #[getter]
    fn latency(&self) -> f64 {
        self.inner.latency
    }

    #[getter]
    fn ask_price(&self) -> f64 {
        self.inner.ask_price
    }

    fn __repr__(&self) -> String {
        format!(
            "AttributeBid(bidder_id={:?}, quality={}, latency={}, ask_price={})",
            self.inner.bidder_id, self.inner.quality, self.inner.latency, self.inner.ask_price
        )
    }
}

/// Scored and eligibility-checked bid entry in `ScoreAuctionResult`.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct ScoredCandidate {
    inner: core::ScoredCandidate,
}

#[pymethods]
impl ScoredCandidate {
    #[getter]
    fn bidder_id(&self) -> &str {
        &self.inner.bidder_id
    }

    #[getter]
    fn gross_valuation(&self) -> f64 {
        self.inner.gross_valuation
    }

    #[getter]
    fn score(&self) -> f64 {
        self.inner.score
    }

    #[getter]
    fn eligible(&self) -> bool {
        self.inner.eligible
    }

    fn __repr__(&self) -> String {
        format!(
            "ScoredCandidate(bidder_id={:?}, score={:.4}, eligible={})",
            self.inner.bidder_id, self.inner.score, self.inner.eligible
        )
    }
}

/// Winner, second-score clearing payment, information rent, and ranked candidates.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct ScoreAuctionResult {
    inner: core::ScoreAuctionResult,
}

#[pymethods]
impl ScoreAuctionResult {
    #[getter]
    fn winner_id(&self) -> Option<&str> {
        self.inner.winner_id.as_deref()
    }

    #[getter]
    fn delivered_quality(&self) -> f64 {
        self.inner.delivered_quality
    }

    #[getter]
    fn delivered_latency(&self) -> f64 {
        self.inner.delivered_latency
    }

    #[getter]
    fn winning_ask(&self) -> f64 {
        self.inner.winning_ask
    }

    #[getter]
    fn clearing_payment(&self) -> f64 {
        self.inner.clearing_payment
    }

    #[getter]
    fn information_rent(&self) -> f64 {
        self.inner.information_rent
    }

    #[getter]
    fn principal_net_surplus(&self) -> f64 {
        self.inner.principal_net_surplus
    }

    #[getter]
    fn benchmark_score(&self) -> f64 {
        self.inner.benchmark_score
    }

    #[getter]
    fn ranked_candidates(&self) -> Vec<ScoredCandidate> {
        self.inner
            .ranked_candidates
            .iter()
            .cloned()
            .map(|inner| ScoredCandidate { inner })
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "ScoreAuctionResult(winner_id={:?}, clearing_payment={:.4}, principal_net_surplus={:.4})",
            self.inner.winner_id, self.inner.clearing_payment, self.inner.principal_net_surplus
        )
    }
}

/// Yeon-Koo Che (1993) multi-attribute second-score procurement auction.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct ScoreAuction {
    inner: core::ScoreAuction,
}

#[pymethods]
impl ScoreAuction {
    #[new]
    #[pyo3(signature = (quality_weight=100.0, quality_exponent=1.0, latency_weight=1.0, latency_exponent=1.0, reserve_score=0.0, min_quality=0.0, max_latency=None))]
    fn new(
        quality_weight: f64,
        quality_exponent: f64,
        latency_weight: f64,
        latency_exponent: f64,
        reserve_score: f64,
        min_quality: f64,
        max_latency: Option<f64>,
    ) -> PyResult<Self> {
        let inner = core::ScoreAuction::new(
            quality_weight,
            quality_exponent,
            latency_weight,
            latency_exponent,
            reserve_score,
            min_quality,
            max_latency,
        )
        .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn evaluate_valuation(&self, quality: f64, latency: f64) -> f64 {
        self.inner.evaluate_valuation(quality, latency)
    }

    fn clear(&self, py: Python<'_>, bids: Vec<AttributeBid>) -> PyResult<ScoreAuctionResult> {
        let core_bids: Vec<core::AttributeBid> = bids.into_iter().map(|b| b.inner).collect();
        let inner = py
            .detach(|| self.inner.clear(&core_bids))
            .map_err(to_py_err)?;
        Ok(ScoreAuctionResult { inner })
    }

    fn clear_batch(
        &self,
        py: Python<'_>,
        batches: Vec<Vec<AttributeBid>>,
    ) -> PyResult<Vec<ScoreAuctionResult>> {
        let core_batches: Vec<Vec<core::AttributeBid>> = batches
            .into_iter()
            .map(|row| row.into_iter().map(|b| b.inner).collect())
            .collect();
        let res = py
            .detach(|| {
                let mut out = Vec::with_capacity(core_batches.len());
                for b in &core_batches {
                    out.push(self.inner.clear(b)?);
                }
                Ok::<Vec<core::ScoreAuctionResult>, core::VickreyError>(out)
            })
            .map_err(to_py_err)?;
        Ok(res
            .into_iter()
            .map(|inner| ScoreAuctionResult { inner })
            .collect())
    }

    fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.to_bytes())
    }

    #[staticmethod]
    fn from_bytes(bytes: &[u8]) -> PyResult<Self> {
        let inner = core::ScoreAuction::from_bytes(bytes).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn __reduce__<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyTuple>)> {
        let cls = py.get_type::<Self>();
        let from_bytes = cls.getattr("from_bytes")?;
        let payload = PyBytes::new(py, &self.inner.to_bytes());
        Ok((from_bytes, PyTuple::new(py, [payload.into_any()])?))
    }

    fn __repr__(&self) -> String {
        "ScoreAuction(...)".to_owned()
    }
}

/// All-or-nothing multi-task package bid for `procure_vcg`.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct PackageBid {
    pub(crate) inner: core::PackageBid,
}

#[pymethods]
impl PackageBid {
    #[new]
    fn new(
        bidder_id: String,
        package_id: String,
        tasks: Vec<String>,
        ask_cost: f64,
    ) -> PyResult<Self> {
        let inner =
            core::PackageBid::new(bidder_id, package_id, tasks, ask_cost).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn bidder_id(&self) -> &str {
        &self.inner.bidder_id
    }

    #[getter]
    fn package_id(&self) -> &str {
        &self.inner.package_id
    }

    #[getter]
    fn tasks(&self) -> Vec<String> {
        self.inner.tasks.clone()
    }

    #[getter]
    fn ask_cost(&self) -> f64 {
        self.inner.ask_cost
    }

    fn __repr__(&self) -> String {
        format!(
            "PackageBid(bidder_id={:?}, package_id={:?}, tasks={:?}, ask_cost={})",
            self.inner.bidder_id, self.inner.package_id, self.inner.tasks, self.inner.ask_cost
        )
    }
}

/// Winning packages, VCG payments, social cost, total spend, and overpayment ratio.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct VcgProcurementResult {
    inner: core::VcgProcurementResult,
}

#[pymethods]
impl VcgProcurementResult {
    #[getter]
    fn winning_package_ids(&self) -> Vec<String> {
        self.inner.winning_package_ids.clone()
    }

    #[getter]
    fn winning_bidders(&self) -> BTreeMap<String, String> {
        self.inner.winning_bidders.clone()
    }

    #[getter]
    fn vcg_payments(&self) -> BTreeMap<String, f64> {
        self.inner.vcg_payments.clone()
    }

    #[getter]
    fn fallback_tasks(&self) -> Vec<String> {
        self.inner.fallback_tasks.clone()
    }

    #[getter]
    fn total_winning_asks(&self) -> f64 {
        self.inner.total_winning_asks
    }

    #[getter]
    fn total_vcg_spend(&self) -> f64 {
        self.inner.total_vcg_spend
    }

    #[getter]
    fn total_social_cost(&self) -> f64 {
        self.inner.total_social_cost
    }

    #[getter]
    fn overpayment_ratio(&self) -> f64 {
        self.inner.overpayment_ratio
    }

    fn __repr__(&self) -> String {
        format!(
            "VcgProcurementResult(winning_package_ids={:?}, total_vcg_spend={:.4})",
            self.inner.winning_package_ids, self.inner.total_vcg_spend
        )
    }
}

/// Anti-shirking base payment, audit pass bonus, slash bond, and expected cost.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct MoralHazardEscrow {
    inner: core::MoralHazardEscrow,
}

#[pymethods]
impl MoralHazardEscrow {
    #[getter]
    fn base_payment(&self) -> f64 {
        self.inner.base_payment
    }

    #[getter]
    fn audit_pass_bonus(&self) -> f64 {
        self.inner.audit_pass_bonus
    }

    #[getter]
    fn audit_fail_slash(&self) -> f64 {
        self.inner.audit_fail_slash
    }

    #[getter]
    fn audit_probability(&self) -> f64 {
        self.inner.audit_probability
    }

    #[getter]
    fn expected_honest_payment(&self) -> f64 {
        self.inner.expected_honest_payment
    }

    #[getter]
    fn limited_liability_rent(&self) -> f64 {
        self.inner.limited_liability_rent
    }

    #[getter]
    fn incentive_margin(&self) -> f64 {
        self.inner.incentive_margin
    }

    #[getter]
    fn total_governance_cost(&self) -> f64 {
        self.inner.total_governance_cost
    }

    fn __repr__(&self) -> String {
        format!(
            "MoralHazardEscrow(base_payment={:.4}, bonus={:.4}, slash={:.4}, q={:.4}, rent={:.4})",
            self.inner.base_payment,
            self.inner.audit_pass_bonus,
            self.inner.audit_fail_slash,
            self.inner.audit_probability,
            self.inner.limited_liability_rent
        )
    }
}

/// Exact discrete Myerson-optimal reserve score, expected surplus, and sale probability.
#[pyclass(module = "vickrey._vickrey", frozen, from_py_object)]
#[derive(Clone)]
pub struct ReserveScoreResult {
    inner: core::ReserveScoreResult,
}

#[pymethods]
impl ReserveScoreResult {
    #[getter]
    fn reserve_score(&self) -> f64 {
        self.inner.reserve_score
    }

    #[getter]
    fn expected_principal_surplus(&self) -> f64 {
        self.inner.expected_principal_surplus
    }

    #[getter]
    fn sale_probability(&self) -> f64 {
        self.inner.sale_probability
    }

    #[getter]
    fn virtual_value_at_reserve(&self) -> f64 {
        self.inner.virtual_value_at_reserve
    }

    #[getter]
    fn num_bidders(&self) -> usize {
        self.inner.num_bidders
    }

    fn __repr__(&self) -> String {
        format!(
            "ReserveScoreResult(reserve_score={:.4}, expected_principal_surplus={:.4}, sale_probability={:.4})",
            self.inner.reserve_score,
            self.inner.expected_principal_surplus,
            self.inner.sale_probability
        )
    }
}

#[pyfunction]
#[pyo3(signature = (score_atoms, num_bidders, outside_option=0.0))]
fn optimal_reserve_score(
    score_atoms: Vec<(f64, f64)>,
    num_bidders: usize,
    outside_option: f64,
) -> PyResult<ReserveScoreResult> {
    let inner = core::optimal_reserve_score(&score_atoms, num_bidders, outside_option)
        .map_err(to_py_err)?;
    Ok(ReserveScoreResult { inner })
}

#[pyfunction]
fn empirical_score_atoms(samples: Vec<f64>) -> PyResult<Vec<(f64, f64)>> {
    core::empirical_score_atoms(&samples).map_err(to_py_err)
}

#[pyfunction]
#[pyo3(signature = (tasks, bids, reserve_cost_per_task=100.0))]
fn procure_vcg(
    py: Python<'_>,
    tasks: Vec<String>,
    bids: Vec<PackageBid>,
    reserve_cost_per_task: f64,
) -> PyResult<VcgProcurementResult> {
    let core_bids: Vec<core::PackageBid> = bids.into_iter().map(|b| b.inner).collect();
    let inner = py
        .detach(|| core::procure_vcg(&tasks, &core_bids, reserve_cost_per_task))
        .map_err(to_py_err)?;
    Ok(VcgProcurementResult { inner })
}

#[pyfunction]
#[pyo3(signature = (honest_cost, shirk_cost, max_slash_bond, audit_probability, fp_rate=0.0, fn_rate=0.0))]
fn design_escrow(
    honest_cost: f64,
    shirk_cost: f64,
    max_slash_bond: f64,
    audit_probability: f64,
    fp_rate: f64,
    fn_rate: f64,
) -> PyResult<MoralHazardEscrow> {
    let inner = core::design_escrow(
        honest_cost,
        shirk_cost,
        max_slash_bond,
        audit_probability,
        fp_rate,
        fn_rate,
    )
    .map_err(to_py_err)?;
    Ok(MoralHazardEscrow { inner })
}

#[pyfunction]
#[pyo3(signature = (honest_cost, shirk_cost, max_slash_bond, audit_cost, fp_rate=0.0, fn_rate=0.0))]
fn optimize_escrow_schedule(
    honest_cost: f64,
    shirk_cost: f64,
    max_slash_bond: f64,
    audit_cost: f64,
    fp_rate: f64,
    fn_rate: f64,
) -> PyResult<MoralHazardEscrow> {
    let inner = core::optimize_escrow_schedule(
        honest_cost,
        shirk_cost,
        max_slash_bond,
        audit_cost,
        fp_rate,
        fn_rate,
    )
    .map_err(to_py_err)?;
    Ok(MoralHazardEscrow { inner })
}

#[pymodule]
fn _vickrey(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<AttributeBid>()?;
    m.add_class::<ScoredCandidate>()?;
    m.add_class::<ScoreAuctionResult>()?;
    m.add_class::<ScoreAuction>()?;
    m.add_class::<PackageBid>()?;
    m.add_class::<VcgProcurementResult>()?;
    m.add_class::<MoralHazardEscrow>()?;
    m.add_class::<ReserveScoreResult>()?;
    m.add_function(wrap_pyfunction!(procure_vcg, m)?)?;
    m.add_function(wrap_pyfunction!(optimal_reserve_score, m)?)?;
    m.add_function(wrap_pyfunction!(empirical_score_atoms, m)?)?;
    m.add_function(wrap_pyfunction!(design_escrow, m)?)?;
    m.add_function(wrap_pyfunction!(optimize_escrow_schedule, m)?)?;
    Ok(())
}
