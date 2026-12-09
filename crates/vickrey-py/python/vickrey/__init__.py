"""Multi-attribute Che score auctions, combinatorial DAG VCG procurement, and moral-hazard escrows."""

from ._vickrey import (
    AttributeBid,
    MoralHazardEscrow,
    PackageBid,
    ReserveScoreResult,
    ScoreAuction,
    ScoreAuctionResult,
    ScoredCandidate,
    VcgProcurementResult,
    design_escrow,
    empirical_score_atoms,
    optimal_reserve_score,
    optimize_escrow_schedule,
    procure_vcg,
)

__version__ = "0.4.1"

__all__ = [
    "AttributeBid",
    "MoralHazardEscrow",
    "PackageBid",
    "ReserveScoreResult",
    "ScoreAuction",
    "ScoreAuctionResult",
    "ScoredCandidate",
    "VcgProcurementResult",
    "design_escrow",
    "empirical_score_atoms",
    "optimal_reserve_score",
    "optimize_escrow_schedule",
    "procure_vcg",
]
