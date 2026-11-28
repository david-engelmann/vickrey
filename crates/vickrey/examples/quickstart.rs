use vickrey::{
    design_escrow, optimize_escrow_schedule, procure_vcg, AttributeBid, PackageBid, ScoreAuction,
};

fn main() -> Result<(), vickrey::VickreyError> {
    let auction = ScoreAuction::new(100.0, 1.0, 2.5, 1.0, 0.0, 0.70, Some(10.0))?;
    let bids = vec![
        AttributeBid::new("frontier_fast", 0.96, 1.8, 14.0)?,
        AttributeBid::new("mid_model", 0.86, 2.4, 9.0)?,
        AttributeBid::new("cheap_slow", 0.74, 6.0, 3.0)?,
    ];
    let cleared = auction.clear(&bids)?;
    println!(
        "Winner: {:?} | Payment: {:.2} (ask {:.2})",
        cleared.winner_id, cleared.clearing_payment, cleared.winning_ask
    );

    let vcg = procure_vcg(
        &["retrieve".into(), "verify".into()],
        &[
            PackageBid::new(
                "bundle_specialist",
                "both",
                vec!["retrieve".into(), "verify".into()],
                11.0,
            )?,
            PackageBid::new("solo_ret", "r", vec!["retrieve".into()], 7.0)?,
            PackageBid::new("solo_ver", "v", vec!["verify".into()], 7.5)?,
        ],
        20.0,
    )?;
    println!("VCG payments: {:?}", vcg.vcg_payments);

    let escrow = optimize_escrow_schedule(12.0, 2.5, 15.0, 4.0, 0.02, 0.06)?;
    let _ = design_escrow(12.0, 2.5, 15.0, escrow.audit_probability, 0.02, 0.06)?;
    println!(
        "Optimal escrow q*={:.3}, total governance cost={:.2}",
        escrow.audit_probability, escrow.total_governance_cost
    );
    Ok(())
}
