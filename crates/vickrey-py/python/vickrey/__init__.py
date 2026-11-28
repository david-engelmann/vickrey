"""Multi-attribute Che score auctions, combinatorial DAG VCG procurement, and moral-hazard escrows."""

from ._vickrey import (
    AttributeBid,
    MoralHazardEscrow,
    PackageBid,
    ScoreAuction,
    ScoreAuctionResult,
    ScoredCandidate,
    VcgProcurementResult,
    design_escrow,
    optimize_escrow_schedule,
    procure_vcg,
)

__all__ = [
    "AttributeBid",
    "MoralHazardEscrow",
    "PackageBid",
    "ScoreAuction",
    "ScoreAuctionResult",
    "ScoredCandidate",
    "VcgProcurementResult",
    "design_escrow",
    "optimize_escrow_schedule",
    "procure_vcg",
]
